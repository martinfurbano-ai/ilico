//! Pantalla Bienvenida. STUB: lo implementa W2.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Bienvenida() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Bienvenida".to_string() titulo="Bienvenida".to_string() bajada="Celia saluda a Sofía".to_string() />
        </AppShell>
    }
}
