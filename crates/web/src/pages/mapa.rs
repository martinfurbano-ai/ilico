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
