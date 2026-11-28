//! Pantalla Pregúntale. STUB: lo implementa W6.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Preguntale() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Pregúntale".to_string() titulo="Pregúntale".to_string() bajada="Pregunta libre".to_string() />
        </AppShell>
    }
}
