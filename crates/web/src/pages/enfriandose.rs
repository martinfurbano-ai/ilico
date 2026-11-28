//! Pantalla Clientes enfriándose. STUB: lo implementa W5.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Enfriandose() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Clientes enfriándose".to_string() titulo="Clientes enfriándose".to_string() bajada="Quién no ha respondido".to_string() />
        </AppShell>
    }
}
