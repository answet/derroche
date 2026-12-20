use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Categoria {
    pub id: i32,
    pub nombre: String,
}

impl fmt::Display for Categoria {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.nombre)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Persona {
    pub id: i32,
    pub nombre: String,
}

impl fmt::Display for Persona {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.nombre)
    }
}

#[derive(Debug, Clone)]
pub struct GastoDetalle {
    pub id: i32,
    pub descripcion: String,
    pub monto: f64,
    pub fecha: String,
    pub categoria: String,
    pub persona: String,
    /// Compra en cuotas a la que pertenece, si la hay.
    pub compra_id: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct TotalMensual {
    pub mes: u32,
    pub anio: i32,
    pub total: f64,
}

/// Ingreso cargado en un mes. Rige también los meses siguientes, hasta el próximo cargado.
#[derive(Debug, Clone, PartialEq)]
pub struct IngresoMensual {
    pub mes: u32,
    pub anio: i32,
    pub monto: f64,
}

#[derive(Debug, Clone)]
pub struct GastoPorCategoria {
    pub categoria: String,
    pub total: f64,
}

#[derive(Debug, Clone)]
pub struct GastoPorPersona {
    pub persona: String,
    pub total: f64,
}

#[derive(Debug, Clone)]
pub struct Configuracion {
    pub mes_default: u32,
    pub anio_default: i32,
}

/// Gasto que se repite todos los meses el mismo día.
#[derive(Debug, Clone, PartialEq)]
pub struct Recurrente {
    pub id: i32,
    pub descripcion: String,
    pub monto: f64,
    pub dia: u32,
    pub categoria_id: i32,
    pub categoria: String,
    pub persona_id: i32,
    pub persona: String,
    pub activo: bool,
    /// Último período ya cargado u omitido.
    pub ultimo_mes: u32,
    pub ultimo_anio: i32,
}

/// Un recurrente que todavía no se cargó en un período.
#[derive(Debug, Clone, PartialEq)]
pub struct RecurrentePendiente {
    pub recurrente: Recurrente,
    pub mes: u32,
    pub anio: i32,
}
