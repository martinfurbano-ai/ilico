# CONTRATOS (S0 los escribe en código tal cual; nadie más los cambia)

## crates/memoria/src/fecha.rs
pub struct Fecha { pub anio: u16, pub mes: u8, pub dia: u8 }  // derive Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash
impl Fecha { pub const fn new(anio,mes,dia)->Self; pub fn dias_hasta(&self, otra: Fecha) -> i64; pub fn texto_largo(&self) -> String /* "lunes 23 de noviembre" */; pub fn texto_corto(&self) -> String /* "23 nov" */ }
pub const HOY: Fecha = Fecha::new(2026, 11, 23);

## crates/memoria/src/model.rs (todo con derive Clone, Debug, PartialEq; enums también Copy, Eq, Hash)
pub enum Area { Direccion, Ventas, Finanzas, Operaciones, Marketing, Legal }
pub enum Fuente { Gmail, WhatsApp, Drive, Calendar, Slack, HojaClientes }
pub struct Persona { pub id: String, pub nombre: String, pub rol: String, pub area: Area }
pub struct Cliente { pub id: String, pub nombre: String, pub segmento: String, pub contacto: String, pub contacto_rol: String, pub ciudad: String, pub canal_preferido: Fuente }
pub struct Registro { pub id: String, pub fuente: Fuente, pub area: Area, pub fecha: Fecha, pub autor_id: String, pub cliente_id: Option<String>, pub titulo: String, pub cuerpo: String, pub ubicacion: String, pub etiquetas: Vec<String> }
pub struct Factura { pub id: String, pub cliente_id: String, pub monto: u64, pub emitida: Fecha, pub vence: Fecha, pub pagada: bool }
pub struct Pedido { pub id: String, pub cliente_id: String, pub fecha: Fecha, pub producto: String, pub kilos: u32, pub precio_kilo: u64 }
pub struct Corpus { pub empresa: String, pub personas: Vec<Persona>, pub clientes: Vec<Cliente>, pub registros: Vec<Registro>, pub facturas: Vec<Factura>, pub pedidos: Vec<Pedido> }
pub struct Cita { pub registro_id: String, pub fuente: Fuente, pub ubicacion: String, pub detalle: String }
pub enum TipoAccion { BorradorCorreo, BorradorWhatsApp, PedirAprobacion, AgendarLlamada }
pub struct Accion { pub id: String, pub tipo: TipoAccion, pub agente: String, pub para: String, pub asunto: String, pub cuerpo: String, pub fuentes: Vec<Cita>, pub requiere_si_de: Option<String> }
pub enum Tono { Bien, Atencion, Riesgo, Neutro }
pub struct Hallazgo { pub id: String, pub titulo: String, pub detalle: String, pub tono: Tono, pub cliente_id: Option<String>, pub fuentes: Vec<Cita>, pub accion: Option<Accion> }
pub struct ClienteFrio { pub cliente: Cliente, pub dias_silencio: i64, pub ultima_senal: String, pub por_que_importa: String, pub siguiente_paso: String, pub borrador: Accion }
pub struct Brief { pub cliente: Cliente, pub quien_decide: String, pub que_compran: Vec<String>, pub ultimo_pedido: Option<Pedido>, pub promesas: Vec<String>, pub problemas_abiertos: Vec<String>, pub que_proponer: Vec<String>, pub fuentes: Vec<Cita> }
pub struct DecisionDescuento { pub cliente: Cliente, pub pedido_pct: u8, pub recomendado_pct: u8, pub veredicto: String, pub razones: Vec<String>, pub condicion: Option<String>, pub borrador: Option<Accion>, pub fuentes: Vec<Cita> }
pub struct Respuesta { pub pregunta: String, pub titulo: String, pub cuerpo: String, pub items: Vec<String>, pub fuentes: Vec<Cita>, pub acciones: Vec<Accion>, pub sabe: bool, pub derivar_a: Option<String> }
pub enum Nodo { Fuente(Fuente), Persona(String), Cliente(String), Tema(String) }
pub struct NodoMapa { pub id: String, pub etiqueta: String, pub nodo: Nodo, pub peso: u32 }
pub struct Hilo { pub de: String, pub a: String, pub peso: u32 }
pub struct Mapa { pub nodos: Vec<NodoMapa>, pub hilos: Vec<Hilo>, pub conteos: Vec<(Fuente, u32)>, pub donde_vive: Vec<(String, String)> }
pub enum Nivel { Completo, SoloResumen, Nunca }
pub enum EstadoRegla { Propuesta, Aprobada, Rechazada }
pub struct ReglaCompartir { pub id: String, pub de: Area, pub a: Area, pub dato: String, pub nivel: Nivel, pub dueno_id: String, pub estado: EstadoRegla, pub por_que: String }

## crates/memoria/src/corpus.rs
pub fn andina() -> Corpus

## crates/memoria/src/motor.rs (todas puras; reciben &Corpus y devuelven datos nuevos)
pub fn hallazgos_primer_dia(c: &Corpus, hoy: Fecha, reglas: &[ReglaCompartir]) -> Vec<Hallazgo>
pub fn clientes_enfriandose(c: &Corpus, hoy: Fecha, dias_minimos: i64, reglas: &[ReglaCompartir]) -> Vec<ClienteFrio>  // hoy no usa cartera: reglas no cambia el resultado (lo vigila una prueba)
pub fn preparar_visita(c: &Corpus, cliente_id: &str, hoy: Fecha, reglas: &[ReglaCompartir]) -> Option<Brief>
pub fn evaluar_descuento(c: &Corpus, cliente_id: &str, pct: u8, hoy: Fecha, reglas: &[ReglaCompartir]) -> Option<DecisionDescuento>
pub fn preguntar(c: &Corpus, texto: &str, hoy: Fecha, reglas: &[ReglaCompartir]) -> Respuesta
pub fn preguntas_sugeridas() -> Vec<String>
pub fn mapa(c: &Corpus) -> Mapa
pub fn mapa_parcial(c: &Corpus, fuentes_conectadas: &[Fuente]) -> Mapa

## crates/memoria/src/permisos.rs
pub fn reglas_propuestas() -> Vec<ReglaCompartir>
pub fn aprobar(reglas: &[ReglaCompartir], id: &str) -> Vec<ReglaCompartir>
pub fn rechazar(reglas: &[ReglaCompartir], id: &str) -> Vec<ReglaCompartir>
pub fn nivel_para(reglas: &[ReglaCompartir], de: Area, a: Area, dato: &str) -> Nivel

## crates/web/src/components.rs (firmas; W1 las implementa, S0 deja stubs que compilan)
AppShell(children)  // barra lateral (escritorio) o barra inferior (teléfono) + barra superior con buscador "Pregúntale"
Encabezado(etiqueta: String, titulo: String, bajada: Option<String>)
Tarjeta(titulo: Option<String>, children)
Etiqueta(texto: String)
Boton(texto: String, variante: Variante, al_hacer_clic: Callback<()>)   // enum Variante { Primario, Secundario, Fantasma }
Estado(texto: String, tono: Tono)          // punto de color + texto, sin píldora
ChipFuente(cita: Cita)
DeDondeSalio(citas: Vec<Cita>)
PanelAprobacion(accion: Accion, al_aprobar: Callback<String>, al_descartar: Callback<String>, al_cerrar: Callback<()>)
Avatar(nombre: String, agente: bool)
Fila(titulo: String, subtitulo: String, children)  // fila de lista con acción a la derecha
Rutas (main.rs): "/" bienvenida, "/entrevista", "/mapa", "/permisos", "/primer-dia", "/enfriandose", "/visita/:cliente", "/descuento", "/preguntale".


## crates/memoria/src/tema.rs (NUEVO, contrato del coordinador; T1 lo implementa con pruebas)
Objetivo: con cualquier fondo, el texto, las cifras y los colores de estado siempre se leen. Lógica pura, sin web.
pub struct Rgb { pub r: u8, pub g: u8, pub b: u8 }   // derive Clone, Copy, Debug, PartialEq, Eq, Hash
impl Rgb { pub const fn new(r,g,b)->Self; pub fn hex(&self)->String /* "#rrggbb" */; pub fn tripleta(&self)->String /* "r g b" para rgb(var(--x) / a) */; pub fn desde_hex(s:&str)->Option<Rgb> }
pub enum Modo { Claro, Oscuro }   // Claro = fondo claro, tinta oscura. derive Clone, Copy, Debug, PartialEq, Eq
pub struct Tema { pub modo: Modo, pub tinta: Rgb, pub tinta_2: Rgb, pub tinta_3: Rgb, pub vidrio: Rgb, pub vidrio_alfa: f32, pub vidrio_alfa_fuerte: f32, pub acento: Rgb, pub acento_tinta: Rgb, pub cifra: Rgb, pub bien: Rgb, pub atencion: Rgb, pub riesgo: Rgb, pub series: [Rgb; 4], pub sombra_alfa: f32 }  // derive Clone, Debug, PartialEq
pub struct Fondo { pub id: String, pub nombre: String, pub css: String /* valor para la propiedad background */, pub muestras: Vec<Rgb> /* colores representativos, para calcular el tema sin canvas */ }  // derive Clone, Debug, PartialEq
pub fn luminancia(c: Rgb) -> f64            // WCAG 2.x, sRGB linealizado
pub fn contraste(a: Rgb, b: Rgb) -> f64     // (L1+0.05)/(L2+0.05), de 1 a 21
pub fn mezclar(arriba: Rgb, abajo: Rgb, alfa: f32) -> Rgb   // composición alfa
pub fn ajustar_para_contraste(color: Rgb, contra: Rgb, minimo: f64) -> Rgb  // conserva el tono (HSL), mueve la luminosidad hacia claro u oscuro, lo que llegue antes; si nada llega, blanco o negro
pub fn tema_para(muestras: &[Rgb]) -> Tema  // ver reglas abajo; muestras vacías = tema por defecto Bosque
pub fn variables_css(t: &Tema) -> Vec<(String, String)>  // pares (nombre, valor) para style.setProperty en :root
pub fn fondos_predefinidos() -> Vec<Fondo>  // 8 fondos, el primero "bosque" (el de Mycelium)

Reglas de tema_para (las pruebas deben comprobar cada una con varios fondos: negro, blanco, gris medio 50 %, amarillo saturado, azul profundo, foto ruidosa con muestras claras y oscuras mezcladas):
1. promedio = media de muestras. modo = Claro si luminancia(promedio) > 0.40, si no Oscuro. Con modo Claro: tinta casi negra cálida (#16150f aprox), vidrio blanco cálido (#fbf9f6). Con Oscuro: tinta crema (#f4f0e8 aprox), vidrio negro cálido (#12130f).
2. Peor caso: para cada muestra se calcula el color compuesto mezclar(vidrio, muestra, alfa). vidrio_alfa empieza en 0.30 (Oscuro) o 0.40 (Claro) y sube de 0.02 en 0.02 hasta que contra TODAS las muestras compuestas: tinta >= 7.0, tinta_2 >= 4.5, tinta_3 >= 4.5. Tope 0.94. vidrio_alfa_fuerte = min(0.97, vidrio_alfa + 0.22).
3. tinta_2 y tinta_3 son la tinta acercada al vidrio (menos contraste) pero cumpliendo lo anterior; tinta_3 nunca baja de 4.5 contra el peor compuesto.
4. acento parte del musgo de Mycelium (#c3dba6 en Oscuro, #3f5a2c en Claro) y se ajusta con ajustar_para_contraste para tener >= 3.0 contra el peor compuesto. acento_tinta = el de mayor contraste entre tinta clara y oscura contra acento, y debe ser >= 4.5.
5. cifra: igual a tinta salvo que el acento tenga >= 4.5 contra el peor compuesto; entonces puede ser tinta (elige siempre el de mayor contraste).
6. bien (verde #7fbf6a), atencion (ámbar #e0b84f), riesgo (rojo #e5735f) y series (oro, musgo, turquesa, lila) se ajustan cada uno a >= 3.0 contra el peor compuesto, conservando el tono.
7. sombra_alfa 0.45 en Oscuro, 0.18 en Claro.
variables_css devuelve exactamente: --tinta, --tinta-2, --tinta-3 (hex), --tinta-rgb (tripleta), --vidrio-rgb (tripleta), --vidrio-alfa, --vidrio-alfa-fuerte (número con 2 decimales), --acento (hex), --acento-rgb (tripleta), --acento-tinta, --cifra, --bien, --atencion, --riesgo, --serie-1..--serie-4 (hex), --sombra-alfa, y color-scheme ("light" o "dark").
Fondos predefinidos (css como gradientes, sin imágenes externas; muestras = los colores de sus paradas más el color medio): bosque (oscuro, oro y musgo, igual al --fondo de main.css), niebla (crema claro), atardecer (naranja y rosa), oceano (azul profundo y turquesa), aurora (verde, turquesa y lila sobre noche), arena (beige cálido claro), grafito (gris medio, el caso difícil), cielo (azul claro).

## crates/web/src/fondo.rs (NUEVO; W7 lo implementa)
#[component] pub fn CapaFondo() -> impl IntoView   // div.capa-fondo con style background = fondo actual; main.rs la monta una vez, antes del router
#[component] pub fn SelectorFondo() -> impl IntoView  // botón "Fondo" + .menu-fondo con .muestras-fondo (8 predefinidos), .subir-fondo (input file de imagen) y nota de contraste ("Contraste mínimo 4.5:1 garantizado")
pub fn aplicar_tema(t: &memoria::tema::Tema)  // escribe variables_css en document.documentElement.style
Imagen subida: FileReader a data URL, se dibuja reducida a 48x48 en un canvas fuera de pantalla, se toman todos los píxeles como muestras (más una rejilla de 6x6 para los extremos) y se llama tema_para. La imagen se guarda reducida (máx. 1920 px, JPEG 0.82) en localStorage "fondo" y se restaura al abrir; si localStorage falla, sigue sin guardar y sin romper. Lo predefinido se guarda por id.


## Cambios v2 (coordinador, tras RESUMEN.md de R1). Ya están en el código de model.rs.
- Area: + Personas. Fuente: + Reunion (cita "minuto N"), + Zoom (sin conectar); HojaClientes eliminado.
- Cliente: + etapa: Etapa {Contacto, Propuesta, Negociacion, Ganado}, + valor: u64, + ultimo_contacto: Fecha, + nuestro: bool (true si no está en el material de Mycelium).
- Corpus: + decisiones: Vec<Decision>, + documentos: Vec<Documento>.
- ReglaCompartir: + revisa: String ("Amanita"). Nuevos: Auditoria {honguito, que_hizo, permiso, cuando}, ArchivoCerebro {ruta, para_que, contenido}.
- Formato de Cita.ubicacion: "Drive > Ventas > Lista de precios 2026", "Llamada con Paula, 23 de noviembre (minuto 14)", "Correo de Martín Rey, 12 de noviembre", "Manual del colaborador 2026, página 12".
- motor.rs: + pub fn bandeja(c: &Corpus, hoy: Fecha, reglas: &[ReglaCompartir]) -> Vec<Accion>
- permisos.rs: + pub fn registro_auditoria(reglas: &[ReglaCompartir]) -> Vec<Auditoria>
- cerebro.rs (NUEVO, A4): pub fn archivos_onboarding(c: &Corpus, respuestas: &[(u8, String)], fuentes: &[Fuente], reglas: &[ReglaCompartir], hoy: Fecha) -> Vec<ArchivoCerebro>
- Ruta nueva "/inicio" (pages/inicio.rs, W6): el Home de Mycelium para Sofía con la Bandeja.
- Datos y textos: los de docs/CONCEPTO.md v2. Los textos de botones de borrador: "Dejar en borradores de Gmail" / "Dejar listo en WhatsApp", "Corregir", "Descartar".

## Cambios A13 (la cartera de Finanzas depende de las reglas de permisos)
- Firmas nuevas: hallazgos_primer_dia, preparar_visita, preguntar, bandeja y clientes_enfriandose reciben `reglas: &[ReglaCompartir]` (último parámetro). En clientes_enfriandose la regla no cambia nada hoy (sus textos no usan cartera, una prueba lo vigila).
- preguntar sobre el estado de un cliente (ej. Café Altura) muestra siempre "con una oportunidad de $X": el valor de pipeline no es cartera (el de Café Altura es 12.600.000, distinto de su deuda de 18.400.000), así que no depende del permiso.
- Los porcentajes de los textos del motor se escriben con `memoria::formato::pct_texto` ("8\u{a0}%", espacio duro U+00A0); las pantallas usan la misma función (web la re-exporta desde enfriandose.rs).
- `permisos::nivel_para` ignora las reglas cuyo dato normalizado queda vacío.
- El motor lee `nivel_para(reglas, Finanzas, Ventas, "cartera")` (sin regla aprobada es Nunca). Completo: como siempre. SoloResumen: solo el total vencido (sin facturas, días ni otros montos). Nunca: sin facturas, montos, días ni cita "Hoja de cartera".
- Con Nunca: preguntar de deuda o cartera devuelve sabe=true, cuerpo "Finanzas todavía no comparte la cartera con Ventas. Pídele el sí a Martín en Permisos.", sin items ni fuentes, derivar_a=Some("Reishi"). bandeja omite acc-recordatorio-* y deja acc-pedido-martin-* sin factura ni días. hallazgos_primer_dia deja h-descuento-* con ese mismo texto y sin acción. preparar_visita quita las líneas de factura y de cobro.
- permisos::nivel_para: solo cuentan las reglas Aprobadas (una propuesta o rechazada ya no tapa a una aprobada); si varias coinciden gana la más restrictiva.
- Web: Inicio, Visita y Primer día leen `estado.reglas` dentro de Memo; Pregúntale la lee al responder. primer_dia.rs ya no filtra por texto de ubicación.

## A15: sesión guardada, rutas y 404 (crates/web/src/estado.rs y main.rs)
- Persistencia: `EstadoApp` guarda en localStorage, clave `ilico.sesion.v1`, un JSON propio (`serde_json`, sin derives en memoria): `{"v":1,"respuestas":[{"pregunta":1,"texto":"..."}],"fuentes":["Gmail"],"reglas":[{"id":"...","nivel":"Completo","estado":"Aprobada"}]}`. De las reglas solo se guardan id, nivel y estado; al restaurar se montan sobre `reglas_propuestas()` (ids o valores desconocidos se ignoran, el texto lo sigue poniendo memoria). JSON roto, estructura mala u otra versión: se ignora y la sesión arranca limpia.
- No se guardan `acciones_aprobadas` ni `acciones_descartadas` (empiezan vacías en cada visita). Con la sesión inicial no se guarda nada y se borra la clave.
- `/entrevista` sigue empezando una entrevista limpia en cada visita (vacía respuestas y fuentes al montarse). Recargar en medio de la entrevista pierde lo respondido; recargar en cualquier otra pantalla lo conserva.
- API pública de estado.rs: `Sesion { respuestas, fuentes, reglas }`, `Sesion::inicial()`, `serializar(&Sesion) -> String`, `deserializar(&str, &[ReglaCompartir]) -> Option<Sesion>`, `texto_a_guardar(&Sesion) -> Option<String>`, `EstadoApp::sesion()`, `EstadoApp::activar_persistencia()` (la llama App una vez).
- `EstadoApp::reiniciar_sesion(&self)`: deja respuestas y fuentes vacías, las seis reglas en Propuesta con su nivel inicial, acciones aprobadas y descartadas vacías, y borra la clave de localStorage. Para "Volver a empezar" de /permisos: si solo se quiere reiniciar las reglas, el `estado.reglas.set(reglas_propuestas())` actual ya se guarda y se restaura bien sin llamar a nada; `reiniciar_sesion` borra además la entrevista y las acciones.
- Router (main.rs): `GestorRuta` pone el título de pestaña "<Página> · Mycelium" por ruta (un `Title` propio de la página, como el de visita con el nombre del cliente, gana por montarse después) y, al cambiar el pathname (no en la primera carga ni al cambiar solo `?q=`), mueve el foco al primer h1 con tabindex -1 y sin aro. Ruta inexistente: `NoEncontrada` (título "Esta página no existe", botón a /inicio y a /).
- index.html trae un indicador de carga (#cargando) que main.rs quita al montar, y un noscript. Dependencia nueva: `serde_json = "1"` en crates/web/Cargo.toml (ya estaba en Cargo.lock).
- CSS nuevo al final de main.css bajo "/* A15 */": h1 con foco, .solo-telefono, .resumen-compacto y .cifras-frios, .cargando y .sin-js.


## Tema: velo de lectura (A16, A17)

- `Tema` trae `velo` (color) y `velo_alfa`. `variables_css` agrega `--velo-fondo` y `--velo-alfa`; la capa `.capa-velo` los pinta sobre la malla o la imagen.
- Criterio: el velo es el mínimo alfa con el que la tinta extrema del modo (blanco en Oscuro, negro en Claro) llega a 7:1 sobre cada muestra velada. Después tinta, tinta_2 (4.5), tinta_3 (5.0) y acento (5.0) se corrigen hacia esa extrema conservando el tono.
- Presets: velo de 0.24 o menos; Bosque, Niebla, Arena y Cielo sin velo.
