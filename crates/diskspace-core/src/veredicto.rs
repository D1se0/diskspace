use crate::{EstadoEvidencia, Evidencia, TipoEvidencia};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Los cinco veredictos, de menor a mayor cautela.
///
/// El orden importa: `max` elige siempre el más prudente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum Veredicto {
    /// Regla verificada y sin bloqueos.
    Listo,
    /// Se recupera, pero cuesta tiempo, red o recompilar.
    Regenerable,
    /// La app no puede conocer su valor.
    DecideTu,
    /// Algo lo necesita ahora mismo.
    EnUso,
    /// La app no lo borra nunca.
    Protegido,
}

/// Decide el veredicto a partir de la regla y las evidencias.
///
/// `regla` es el veredicto base de una regla verificada, o `None` si ninguna
/// coincide. Cada evidencia solo puede mantener o endurecer el resultado.
#[must_use]
pub fn decidir(regla: Option<Veredicto>, evidencias: &[Evidencia]) -> Veredicto {
    let base = regla.unwrap_or(Veredicto::DecideTu);
    evidencias
        .iter()
        .map(minimo_exigido)
        .fold(base, Veredicto::max)
}

/// Veredicto más favorable que admite una evidencia.
fn minimo_exigido(e: &Evidencia) -> Veredicto {
    use EstadoEvidencia as E;
    use TipoEvidencia as T;
    match (e.estado, e.tipo) {
        (E::AFavor, _) => Veredicto::Listo,
        (E::EnContra, T::Proteccion) => Veredicto::Protegido,
        // Si no se sabe si una ruta está protegida, se trata como protegida.
        (E::NoComprobable, T::Proteccion) => Veredicto::Protegido,
        (
            E::EnContra,
            T::Abierto | T::Propietario | T::Referencia | T::ProyectoActivo | T::Antiguedad,
        ) => Veredicto::EnUso,
        (E::EnContra, T::Regenerable | T::Nube | T::CopiaUnica) => Veredicto::DecideTu,
        // Sin poder descartar un uso, nunca se propone automáticamente.
        (E::NoComprobable, T::Antiguedad) => Veredicto::Listo,
        (E::NoComprobable, _) => Veredicto::Regenerable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn veredicto() -> impl Strategy<Value = Veredicto> {
        use Veredicto::*;
        prop::sample::select(vec![Listo, Regenerable, DecideTu, EnUso, Protegido])
    }

    fn evidencia() -> impl Strategy<Value = Evidencia> {
        use EstadoEvidencia::*;
        use TipoEvidencia::*;
        (
            prop::sample::select(vec![
                Proteccion,
                Abierto,
                Propietario,
                Referencia,
                ProyectoActivo,
                Regenerable,
                Nube,
                CopiaUnica,
                Antiguedad,
            ]),
            prop::sample::select(vec![AFavor, EnContra, NoComprobable]),
        )
            .prop_map(|(tipo, estado)| Evidencia::nueva(tipo, estado))
    }

    proptest! {
        #[test]
        fn sin_regla_nunca_esta_listo(ev in prop::collection::vec(evidencia(), 0..12)) {
            prop_assert!(decidir(None, &ev) >= Veredicto::DecideTu);
        }

        #[test]
        fn anadir_evidencia_nunca_mejora(
            regla in prop::option::of(veredicto()),
            ev in prop::collection::vec(evidencia(), 0..12),
            extra in evidencia(),
        ) {
            let antes = decidir(regla, &ev);
            let mut mas = ev;
            mas.push(extra);
            prop_assert!(decidir(regla, &mas) >= antes);
        }

        #[test]
        fn el_orden_no_influye(
            regla in prop::option::of(veredicto()),
            ev in prop::collection::vec(evidencia(), 0..12),
        ) {
            let mut reves = ev.clone();
            reves.reverse();
            prop_assert_eq!(decidir(regla, &ev), decidir(regla, &reves));
        }
    }

    #[test]
    fn un_bloqueo_pesa_mas_que_todo_lo_favorable() {
        use EstadoEvidencia::*;
        let ev = [
            Evidencia::nueva(TipoEvidencia::Regenerable, AFavor),
            Evidencia::nueva(TipoEvidencia::Antiguedad, AFavor),
            Evidencia::nueva(TipoEvidencia::Abierto, EnContra),
        ];
        assert_eq!(decidir(Some(Veredicto::Listo), &ev), Veredicto::EnUso);
    }

    #[test]
    fn regla_limpia_queda_lista() {
        assert_eq!(decidir(Some(Veredicto::Listo), &[]), Veredicto::Listo);
    }
}
