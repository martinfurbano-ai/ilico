//! Pantalla Bienvenida (W2): primer contacto con Celia. Una promesa y un solo botón: Empezar.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use memoria::fecha::{Fecha, HOY};

use super::entrevista::{FUENTES_DE_LAURA, cita_de_fuente};
use crate::components::{AppShell, Avatar, ChipFuente, Encabezado, Fila, TamanoAvatar, Tarjeta};

/// Lo que va a pasar, en orden, con el tiempo que toma (suman los 4 minutos que promete Celia).
const PASOS: [(&str, &str, &str); 3] = [
    (
        "Me cuentas cómo trabajas",
        "Cinco preguntas cortas, puedes saltar las que quieras",
        "2 min",
    ),
    (
        "Miro dónde vive tu información",
        "Correos, archivos, chats y reuniones que Laura ya conectó",
        "1 min",
    ),
    (
        "Te muestro lo que tu equipo ya sabe y tú no",
        "Tres hallazgos con sus fuentes",
        "1 min",
    ),
];

/// "lunes 23 de noviembre" con la primera letra en mayúscula.
fn fecha_con_mayuscula(fecha: Fecha) -> String {
    let texto = fecha.texto_largo();
    let mut letras = texto.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
        None => texto,
    }
}

#[component]
pub fn Bienvenida() -> impl IntoView {
    let fuentes = FUENTES_DE_LAURA
        .iter()
        .map(|f| view! { <ChipFuente cita=cita_de_fuente(*f) /> })
        .collect_view();
    let pasos = PASOS
        .iter()
        .map(|(titulo, detalle, tiempo)| {
            view! {
                <Fila titulo=titulo.to_string() subtitulo=detalle.to_string()>
                    <span class="mono texto-3">{*tiempo}</span>
                </Fila>
            }
        })
        .collect_view();
    view! {
        <Title text="Bienvenida · Mycelium" />
        <AppShell>
            <Encabezado
                etiqueta=fecha_con_mayuscula(HOY)
                titulo="Buenas tardes, Sofía.".to_string()
                bajada="En 4 minutos armamos tu espacio de ventas y te muestro lo que tu equipo ya sabe y tú no."
                    .to_string()
            />
            <div class="dos-columnas">
                <Tarjeta>
                    <div class="fila-h">
                        <Avatar nombre="Celia".to_string() agente=true tamano=TamanoAvatar::Grande />
                        <div>
                            <h2 class="titulo-s">"Celia"</h2>
                            <p class="texto-3">"Jefa de gabinete de Mycelium"</p>
                        </div>
                    </div>
                    <p class="texto">
                        "Soy Celia. Laura ya conectó el cerebro de Andina Alimentos y me pidió que te ayude a montar el de ventas."
                    </p>
                    <p class="texto-2">
                        "Solo leo lo que Laura conectó y dejo borradores. Nada sale sin tu sí."
                    </p>
                    <div class="fila-h">
                        <A href="/entrevista" attr:class="boton boton-primario">
                            "Empezar"
                        </A>
                        <span class="texto-3">"Toma unos 4 minutos"</span>
                    </div>
                </Tarjeta>
                <Tarjeta titulo="Así va a ir".to_string()>
                    <div>{pasos}</div>
                </Tarjeta>
            </div>
            <Tarjeta titulo="Lo que Laura ya conectó".to_string()>
                <p class="texto-2">
                    "Por aquí empiezo. Tú me dices cuáles usas de verdad."
                </p>
                <div class="fuentes">{fuentes}</div>
            </Tarjeta>
        </AppShell>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAYA: char = '\u{2014}';

    #[test]
    fn la_fecha_de_hoy_empieza_en_mayuscula() {
        assert_eq!(fecha_con_mayuscula(HOY), "Lunes 23 de noviembre");
    }

    #[test]
    fn los_pasos_suman_cuatro_minutos_y_no_tienen_raya_larga() {
        let minutos: u32 = PASOS
            .iter()
            .map(|(_, _, t)| t.split_whitespace().next().unwrap().parse::<u32>().unwrap())
            .sum();
        assert_eq!(minutos, 4);
        for (a, b, c) in PASOS {
            assert!(!a.contains(RAYA) && !b.contains(RAYA) && !c.contains(RAYA));
        }
    }
}
