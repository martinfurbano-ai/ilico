//! Mycelium: onboarding del segundo cerebro (prototipo). App Leptos CSR.

// Los componentes y el estado compartido existen antes de que las paginas los usen (andamio de S0).
// Sin esto, clippy -D warnings falla por props y campos "nunca leidos" mientras se integran los agentes.
#![allow(dead_code)]

mod components;
mod estado;
mod fondo;
mod pages;

use estado::EstadoApp;
use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use pages::{
    Bienvenida, Descuento, Enfriandose, Entrevista, Inicio, Mapa, Permisos, Preguntale, PrimerDia,
    Visita,
};

#[component]
fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(EstadoApp::nuevo());
    view! {
        <Title text="Mycelium" />
        <fondo::CapaFondo />
        <Router>
            <Routes fallback=|| view! { <Bienvenida /> }>
                <Route path=path!("/") view=Bienvenida />
                <Route path=path!("/entrevista") view=Entrevista />
                <Route path=path!("/inicio") view=Inicio />
                <Route path=path!("/mapa") view=Mapa />
                <Route path=path!("/permisos") view=Permisos />
                <Route path=path!("/primer-dia") view=PrimerDia />
                <Route path=path!("/enfriandose") view=Enfriandose />
                <Route path=path!("/visita/:cliente") view=Visita />
                <Route path=path!("/descuento") view=Descuento />
                <Route path=path!("/preguntale") view=Preguntale />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
