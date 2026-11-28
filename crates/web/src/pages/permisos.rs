//! Pantalla Permisos. STUB: lo implementa W4.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Permisos() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Permisos".to_string() titulo="Permisos".to_string() bajada="Qué comparte cada área".to_string() />
        </AppShell>
    }
}
