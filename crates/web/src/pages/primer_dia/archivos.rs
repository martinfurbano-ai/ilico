//! "Lo que se guardó en tu cerebro": los archivos markdown del onboarding, cada uno con su
//! para qué sirve y un visor legible (lectura o archivo tal cual).

use leptos::prelude::*;
use memoria::cerebro::archivos_onboarding;
use memoria::fecha::HOY;
use memoria::model::ArchivoCerebro;

use super::fuentes_efectivas;
use super::markdown::{Bloque, Lectura, Trozo, lectura_en_espanol, leer};
use crate::components::TextoConCodigos;
use crate::estado::{EstadoApp, RespuestaEntrevista};

/// El primero que se abre solo: el que Claude carga al empezar cada sesión.
const ARCHIVO_INICIAL: &str = "CLAUDE.md";
const ALTO_VISOR: &str = "max-height: 420px; overflow-y: auto";

/// Las respuestas de la entrevista como las pide cerebro: (número de pregunta, texto).
fn a_respuestas(respuestas: &[RespuestaEntrevista]) -> Vec<(u8, String)> {
    respuestas
        .iter()
        .map(|r| (r.pregunta, r.texto.clone()))
        .collect()
}

/// Id seguro para aria-controls: solo letras y números ASCII, lo demás pasa a guion.
fn id_panel(ruta: &str) -> String {
    let limpio: String = ruta
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("archivo-{limpio}")
}

/// El nombre que ve una persona de ventas. La ruta del archivo queda aparte, como detalle técnico.
fn nombre_legible(ruta: &str) -> String {
    match ruta {
        "CLAUDE.md" => return "Memoria de ventas".to_string(),
        "Home/About Me.md" => return "Tu perfil".to_string(),
        _ => {}
    }
    let (carpeta, archivo) = ruta.rsplit_once('/').unwrap_or(("", ruta));
    let base = archivo.strip_suffix(".md").unwrap_or(archivo);
    match carpeta {
        "CRM" => format!("Ficha de {base}"),
        "Decisiones" => format!("Decisión: {}", sin_fecha_inicial(base)),
        _ => base.to_string(),
    }
}

/// "2026-11-28 Descuento Café Altura" pasa a "Descuento Café Altura".
fn sin_fecha_inicial(nombre: &str) -> &str {
    match nombre.split_once(' ') {
        Some((fecha, resto)) if fecha.len() == 10 && fecha.matches('-').count() == 2 => resto,
        _ => nombre,
    }
}

fn texto_boton(abierto: bool) -> &'static str {
    if abierto { "Cerrar" } else { "Ver" }
}

#[component]
pub fn SeccionArchivos() -> impl IntoView {
    let estado = EstadoApp::usar();
    let archivos = Memo::new(move |_| {
        let respuestas = estado.respuestas.with(|r| a_respuestas(r));
        let fuentes = estado.fuentes_conectadas.with(|f| fuentes_efectivas(f));
        estado.reglas.with(|reglas| {
            estado
                .corpus
                .with_value(|c| archivos_onboarding(c, &respuestas, &fuentes, reglas, HOY))
        })
    });
    let abierto = RwSignal::new(Some(ARCHIVO_INICIAL.to_string()));

    view! {
        <section class="pila" aria-labelledby="titulo-archivos">
            <h2 class="titulo-l" id="titulo-archivos">"Lo que se guardó en tu cerebro"</h2>
            <div class="tarjeta subir">
                <p class="texto">
                    "Son archivos de texto simple, ordenados como los lee un segundo cerebro. Cualquier IA puede abrirlos."
                </p>
                <p class="texto-3">
                    {move || format!("{} archivos. Se actualizan con tus permisos y tus respuestas.", archivos.with(Vec::len))}
                </p>
                <Show
                    when=move || !archivos.with(Vec::is_empty)
                    fallback=|| {
                        view! {
                            <p class="texto-2">
                                "Todavía no se guardó nada. Termina la entrevista y Celia deja aquí tus archivos."
                            </p>
                        }
                    }
                >
                    <div role="list" aria-label="Archivos de tu cerebro">
                        <For
                            each=move || archivos.get()
                            key=|a| a.ruta.clone()
                            children=move |a| view! { <FilaArchivo ruta=a.ruta archivos=archivos abierto=abierto /> }
                        />
                    </div>
                </Show>
            </div>
        </section>
    }
}

/// Una fila por archivo: ruta, para qué sirve y el botón que despliega el visor debajo.
#[component]
fn FilaArchivo(
    ruta: String,
    archivos: Memo<Vec<ArchivoCerebro>>,
    abierto: RwSignal<Option<String>>,
) -> impl IntoView {
    let actual = {
        let ruta = ruta.clone();
        move || archivos.with(|l| l.iter().find(|a| a.ruta == ruta).cloned())
    };
    let esta_abierto = {
        let ruta = ruta.clone();
        Memo::new(move |_| abierto.with(|a| a.as_deref() == Some(ruta.as_str())))
    };
    let alternar = {
        let ruta = ruta.clone();
        move |_| {
            let nuevo = (!esta_abierto.get_untracked()).then(|| ruta.clone());
            abierto.set(nuevo);
        }
    };
    let id = id_panel(&ruta);
    let nombre = nombre_legible(&ruta);
    let nombre_boton = nombre.clone();
    let para_que = {
        let actual = actual.clone();
        move || actual().map(|a| a.para_que).unwrap_or_default()
    };
    view! {
        <div role="listitem">
            <div class="fila">
                <div class="fila-cuerpo">
                    <span class="fila-titulo">{nombre.clone()}</span>
                    <span class="fila-sub">{para_que}</span>
                    <span class="fila-sub mono" style="overflow-wrap: anywhere">{ruta.clone()}</span>
                </div>
                <button
                    type="button"
                    class="boton boton-secundario"
                    aria-expanded=move || esta_abierto.get().to_string()
                    aria-controls=id.clone()
                    aria-label=move || format!("{} {}", texto_boton(esta_abierto.get()), nombre_boton)
                    on:click=alternar
                >
                    {move || texto_boton(esta_abierto.get())}
                </button>
            </div>
            <div id=id>
                <Show when=move || esta_abierto.get()>
                    {
                        let actual = actual.clone();
                        move || actual().map(|a| view! { <Visor archivo=a /> })
                    }
                </Show>
            </div>
        </div>
    }
}

/// El panel legible de un archivo: modo lectura (markdown ya interpretado) o archivo tal cual.
#[component]
fn Visor(archivo: ArchivoCerebro) -> impl IntoView {
    let crudo = RwSignal::new(false);
    let lectura = lectura_en_espanol(&leer(&archivo.contenido));
    let contenido = archivo.contenido.clone();
    let nombre = format!("Contenido de {}", nombre_legible(&archivo.ruta));
    let modo = move |texto: &'static str, es_crudo: bool| {
        view! {
            <button
                type="button"
                style="min-height: 44px"
                aria-pressed=move || (crudo.get() == es_crudo).to_string()
                on:click=move |_| crudo.set(es_crudo)
            >
                {texto}
            </button>
        }
    };
    view! {
        <div class="tarjeta-plana pila" style="margin: 4px 0 12px">
            <div class="segmentos" role="group" aria-label="Cómo ver el archivo" style="align-self: flex-start">
                {modo("Lectura", false)}
                {modo("Archivo", true)}
            </div>
            <div style=ALTO_VISOR tabindex="0" role="region" aria-label=nombre>
                {move || {
                    if crudo.get() {
                        view! { <pre class="borrador mono" style="margin: 0; overflow-wrap: anywhere">{contenido.clone()}</pre> }
                            .into_any()
                    } else {
                        vista_lectura(lectura.clone()).into_any()
                    }
                }}
            </div>
        </div>
    }
}

fn vista_lectura(l: Lectura) -> impl IntoView {
    let datos = l.datos.map(|d| {
        view! {
            <details>
                <summary class="texto-2" style="min-height: 44px; display: flex; align-items: center; cursor: pointer">
                    "Datos del archivo (los lee la IA)"
                </summary>
                <pre class="borrador mono" style="margin: 0 0 8px; overflow-wrap: anywhere">{d}</pre>
            </details>
        }
    });
    view! {
        <div class="pila">
            {datos}
            {l.bloques.into_iter().map(vista_bloque).collect_view()}
        </div>
    }
}

fn vista_trozos(trozos: Vec<Trozo>) -> impl IntoView {
    trozos
        .into_iter()
        .map(|t| match t {
            Trozo::Texto(s) => view! { <TextoConCodigos texto=s /> }.into_any(),
            Trozo::Negrita(s) => view! { <strong><TextoConCodigos texto=s.clone() /></strong> }.into_any(),
            Trozo::Cursiva(s) => view! { <em><TextoConCodigos texto=s.clone() /></em> }.into_any(),
            Trozo::Enlace(s) => {
                view! { <span class="mono" style="color: var(--acento-texto, var(--acento))"><TextoConCodigos texto=s.clone() /></span> }.into_any()
            }
        })
        .collect_view()
}

/// Nivel de encabezado HTML de un titulo del markdown. La seccion de archivos es un h2 y el visor
/// no pone titulo propio, asi que el "#" es un h3 y cada nivel baja uno, sin pasar de h6.
fn nivel_html(nivel_markdown: u8) -> u8 {
    nivel_markdown.clamp(1, 4) + 2
}

fn vista_bloque(b: Bloque) -> AnyView {
    match b {
        Bloque::Titulo { nivel, texto } => {
            let contenido = vista_trozos(texto);
            // El tamano lo da la clase, no el nivel: asi el aspecto no cambia.
            match nivel_html(nivel) {
                3 => view! { <h3 class="titulo-m">{contenido}</h3> }.into_any(),
                4 => view! { <h4 class="titulo-s">{contenido}</h4> }.into_any(),
                5 => view! { <h5 class="etiqueta">{contenido}</h5> }.into_any(),
                _ => view! { <h6 class="etiqueta">{contenido}</h6> }.into_any(),
            }
        }
        Bloque::Parrafo(texto) => view! { <p class="texto">{vista_trozos(texto)}</p> }.into_any(),
        Bloque::Linea => view! { <hr class="separador" /> }.into_any(),
        Bloque::Lista { ordenada, items } => {
            let filas = items
                .into_iter()
                .map(|i| view! { <li>{vista_trozos(i)}</li> })
                .collect_view();
            let estilo =
                "margin: 0; padding-left: 22px; display: flex; flex-direction: column; gap: 6px";
            if ordenada {
                view! { <ol style=estilo>{filas}</ol> }.into_any()
            } else {
                view! { <ul style=estilo>{filas}</ul> }.into_any()
            }
        }
        Bloque::Tabla { cabecera, filas } => vista_tabla(cabecera, filas),
    }
}

fn vista_tabla(cabecera: Vec<Vec<Trozo>>, filas: Vec<Vec<Vec<Trozo>>>) -> AnyView {
    let celda = "text-align: left; vertical-align: top; padding: 8px 12px 8px 0; border-bottom: 1px solid var(--linea)";
    let encabezados = cabecera
        .into_iter()
        .map(|c| view! { <th style=celda>{vista_trozos(c)}</th> })
        .collect_view();
    let cuerpo = filas
        .into_iter()
        .map(|fila| {
            let celdas = fila
                .into_iter()
                .map(|c| view! { <td style=celda>{vista_trozos(c)}</td> })
                .collect_view();
            view! { <tr>{celdas}</tr> }
        })
        .collect_view();
    view! {
        <div style="overflow-x: auto">
            <table style="border-collapse: collapse; width: 100%; font-size: 13.5px">
                <thead>
                    <tr>{encabezados}</tr>
                </thead>
                <tbody>{cuerpo}</tbody>
            </table>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_titulos_del_archivo_cuelgan_de_la_seccion_sin_saltar_niveles() {
        // La seccion es un h2 y el visor no tiene titulo propio: el primer nivel del markdown es h3.
        assert_eq!(nivel_html(1), 3);
        assert_eq!(nivel_html(2), 4);
        assert_eq!(nivel_html(3), 5);
        assert_eq!(nivel_html(4), 6);
        // Un markdown con mas niveles (o ninguno valido) nunca pasa de h6 ni baja de h3.
        assert_eq!(nivel_html(9), 6);
        assert_eq!(nivel_html(0), 3);
    }

    #[test]
    fn las_respuestas_pasan_a_pares_numero_texto() {
        let r = vec![
            RespuestaEntrevista {
                pregunta: 1,
                texto: "precios".to_string(),
            },
            RespuestaEntrevista {
                pregunta: 4,
                texto: "visitas".to_string(),
            },
        ];
        assert_eq!(
            a_respuestas(&r),
            vec![(1, "precios".to_string()), (4, "visitas".to_string())]
        );
        assert!(a_respuestas(&[]).is_empty());
    }

    #[test]
    fn el_id_del_panel_es_ascii_y_distinto_por_archivo() {
        assert_eq!(id_panel("CLAUDE.md"), "archivo-CLAUDE-md");
        assert_eq!(id_panel("CRM/Paula Ríos.md"), "archivo-CRM-Paula-R-os-md");
        let rutas = [
            "CLAUDE.md",
            "Home/About Me.md",
            "CRM/Martín.md",
            "CRM/Martín Rey.md",
            "Mapa/Dónde vive cada cosa.md",
        ];
        let mut ids: Vec<String> = rutas.iter().map(|r| id_panel(r)).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), rutas.len());
    }

    #[test]
    fn cada_archivo_tiene_un_nombre_en_espanol_simple() {
        assert_eq!(nombre_legible("CLAUDE.md"), "Memoria de ventas");
        assert_eq!(nombre_legible("Home/About Me.md"), "Tu perfil");
        assert_eq!(nombre_legible("CRM/Martín.md"), "Ficha de Martín");
        assert_eq!(
            nombre_legible("Mapa/Dónde vive cada cosa.md"),
            "Dónde vive cada cosa"
        );
        assert_eq!(
            nombre_legible("Decisiones/2026-11-28 Descuento Café Altura.md"),
            "Decisión: Descuento Café Altura"
        );
        // Una ruta que no conocemos se muestra sin carpeta ni extensión.
        assert_eq!(nombre_legible("Otros/Notas sueltas.md"), "Notas sueltas");
    }

    #[test]
    fn ningun_nombre_ni_titulo_de_los_archivos_reales_sale_en_ingles() {
        use memoria::corpus::andina;
        use memoria::model::Fuente;
        let fuentes = [
            Fuente::Gmail,
            Fuente::WhatsApp,
            Fuente::Drive,
            Fuente::Calendar,
            Fuente::Slack,
            Fuente::Reunion,
        ];
        let todos = archivos_onboarding(&andina(), &[], &fuentes, &[], HOY);
        assert!(!todos.is_empty());
        let ingles = [
            "Memory",
            "About Me",
            "(Me)",
            "(Current Focus)",
            "(People)",
            "(Tools I Use)",
            "(Key Terms)",
            "(Vault Map)",
            "(Rules)",
            "(Identity)",
            "(Work)",
            "(Relationships)",
            "(Boundaries)",
            "(Notes)",
        ];
        for a in &todos {
            let nombre = nombre_legible(&a.ruta);
            assert!(!nombre.ends_with(".md"), "{nombre}");
            assert!(!nombre.contains("About Me"), "{nombre}");
            for b in lectura_en_espanol(&leer(&a.contenido)).bloques {
                if let Bloque::Titulo { texto, .. } = b {
                    let plano: String = texto
                        .iter()
                        .map(|t| match t {
                            Trozo::Texto(s)
                            | Trozo::Negrita(s)
                            | Trozo::Cursiva(s)
                            | Trozo::Enlace(s) => s.as_str(),
                        })
                        .collect();
                    for e in ingles {
                        assert!(!plano.contains(e), "{} muestra \"{plano}\"", a.ruta);
                    }
                }
            }
        }
    }

    #[test]
    fn el_boton_dice_ver_o_cerrar() {
        assert_eq!(texto_boton(false), "Ver");
        assert_eq!(texto_boton(true), "Cerrar");
    }
}
