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
pub fn hallazgos_primer_dia(c: &Corpus, hoy: Fecha) -> Vec<Hallazgo>
pub fn clientes_enfriandose(c: &Corpus, hoy: Fecha, dias_minimos: i64) -> Vec<ClienteFrio>
pub fn preparar_visita(c: &Corpus, cliente_id: &str, hoy: Fecha) -> Option<Brief>
pub fn evaluar_descuento(c: &Corpus, cliente_id: &str, pct: u8, hoy: Fecha, reglas: &[ReglaCompartir]) -> Option<DecisionDescuento>
pub fn preguntar(c: &Corpus, texto: &str, hoy: Fecha) -> Respuesta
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
