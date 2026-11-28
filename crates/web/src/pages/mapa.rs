//! Pantalla Mapa vivo. STUB: lo implementa W3.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Mapa() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Mapa vivo".to_string() titulo="Mapa vivo".to_string() bajada="Dónde vive la información".to_string() />
        </AppShell>
    }
}

/// Mapa vivo reutilizable (W3 lo implementa; W2 lo usa en la entrevista).
/// `fuentes`: fuentes conectadas; con todas, es el mapa completo. `compacto`: versión para la columna de la entrevista.
#[component]
pub fn MapaVivo(
    #[prop(into)] fuentes: Signal<Vec<memoria::model::Fuente>>,
    #[prop(optional)] compacto: bool,
) -> impl IntoView {
    let _ = compacto;
    view! { <div class="mapa">{move || format!("{} fuentes", fuentes.get().len())}</div> }
}
