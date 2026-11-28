//! Pantalla Primer día. STUB: lo implementa W4.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn PrimerDia() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Primer día".to_string() titulo="Primer día".to_string() bajada="Lo que tu equipo ya sabe y tú no".to_string() />
        </AppShell>
    }
}
