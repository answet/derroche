use rusqlite::Connection;
use chrono::NaiveDate;
use crate::models::{Categoria, GastoDetalle, Persona, TotalMensual, GastoPorCategoria, GastoPorPersona, Configuracion, IngresoMensual, Recurrente, RecurrentePendiente, DatosRecurrentes};
use crate::formato::{periodo_anterior, periodo_siguiente};

pub const CATEGORIA_SIN_CATEGORIA_ID: i32 = 1;
pub const PERSONA_GENERAL_ID: i32 = 1;

pub fn agregar_categoria(
    conn: &Connection,
    nombre: &str,
    ) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO categorias (nombre) VALUES (?1)",
        [nombre],
    )?;

    Ok(())
}

pub fn obtener_categorias(
    conn: &Connection,
    ) -> rusqlite::Result<Vec<Categoria>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre FROM categorias"
    )?;

    let categorias = stmt
        .query_map([], |row| {
            Ok(Categoria {
                id: row.get(0)?,
                nombre: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(categorias)
}

pub fn eliminar_categoria(conn: &Connection, id: i32) -> rusqlite::Result<()> {
    if id == CATEGORIA_SIN_CATEGORIA_ID {
        return  Err(rusqlite::Error::InvalidParameterName(
            "No se puede eliminar 'Sin Categoria'".to_string(),
        ));
    }

    let tx = conn.unchecked_transaction()?;

    tx.execute(
        "
        UPDATE gastos
        SET categoria_id = ?1
        WHERE categoria_id = ?2
        ",
        (CATEGORIA_SIN_CATEGORIA_ID, id),
    )?;

    tx.execute(
        "UPDATE recurrentes SET categoria_id = ?1 WHERE categoria_id = ?2",
        (CATEGORIA_SIN_CATEGORIA_ID, id),
    )?;

    tx.execute(
        "
        DELETE FROM categorias
        WHERE id = ?1
        ",
        [id],
    )?;

    tx.commit()?;

    Ok(())
}

pub fn agregar_persona(conn: &Connection, nombre: &str) -> rusqlite::Result<()> {
    conn.execute(
        "
        INSERT INTO personas (nombre) VALUES (?1)
        ",
        [nombre],
    )?;

    Ok(())
}

pub fn obtener_personas(conn: &Connection) -> rusqlite::Result<Vec<Persona>> {
    let mut stmt = conn.prepare("SELECT id, nombre FROM personas")?;

    let personas = stmt
        .query_map([], |row| {
            Ok(Persona {
                id: row.get(0)?,
                nombre: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(personas)
}

pub fn eliminar_persona(conn: &Connection, id: i32) -> rusqlite::Result<()> {

    if id == PERSONA_GENERAL_ID {
        return Err(rusqlite::Error::InvalidParameterName(
            "No se puede eliminar 'General'".to_string(),
        ));
    }

    let tx = conn.unchecked_transaction()?;

    tx.execute(
        "
        UPDATE gastos
        SET persona_id = ?1
        WHERE persona_id = ?2
        ",
        (PERSONA_GENERAL_ID, id),
    )?;

    tx.execute(
        "UPDATE recurrentes SET persona_id = ?1 WHERE persona_id = ?2",
        (PERSONA_GENERAL_ID, id),
    )?;

    tx.execute(
        "
        DELETE FROM personas
        WHERE id = ?1
        ",
        [id],
    )?;

    tx.commit()?;

    Ok(())
}

pub fn agregar_gasto(
    conn: &Connection,
    descripcion: &str,
    monto: f64,
    fecha: &str,
    categoria_id: i32,
    persona_id: i32
    ) -> rusqlite::Result<()> {

    validar_datos_gasto(monto, fecha)?;

    conn.execute(
        "
        INSERT INTO gastos
        (descripcion, monto, fecha, categoria_id, persona_id)
        VALUES (?1, ?2, ?3, ?4, ?5)
        ",
        (
            descripcion,
            monto,
            fecha,
            categoria_id,
            persona_id,
        ),
    )?;

    Ok(())
}

/// Reparte el total en `cuotas` montos redondeados al centavo; la última absorbe la diferencia.
pub fn repartir_cuotas(total: f64, cuotas: u32) -> Vec<f64> {
    let cuotas = cuotas.max(1);
    let total_centavos = (total * 100.0).round() as i64;
    let cuota = (total_centavos as f64 / cuotas as f64).round() as i64;
    let ultima = total_centavos - cuota * (cuotas as i64 - 1);

    (0..cuotas)
        .map(|numero| if numero + 1 == cuotas { ultima } else { cuota })
        .map(|centavos| centavos as f64 / 100.0)
        .collect()
}

/// Total a pagar con un recargo porcentual sobre el precio.
pub fn total_con_interes(total: f64, interes: f64) -> f64 {
    ((total * (1.0 + interes / 100.0)) * 100.0).round() / 100.0
}

/// Registra una compra en cuotas: un gasto por mes desde `fecha`, con el mismo día
/// (o el último del mes si no existe).
#[allow(clippy::too_many_arguments)]
pub fn agregar_gasto_en_cuotas(
    conn: &Connection,
    descripcion: &str,
    total: f64,
    interes: f64,
    cuotas: u32,
    fecha: &str,
    categoria_id: i32,
    persona_id: i32,
) -> rusqlite::Result<()> {
    validar_datos_gasto(total, fecha)?;

    if cuotas < 2 {
        return Err(rusqlite::Error::InvalidParameterName(
            "Una compra en cuotas necesita al menos 2 cuotas".to_string(),
        ));
    }

    if !interes.is_finite() || interes < 0.0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "El interés no puede ser negativo".to_string(),
        ));
    }

    let inicio = NaiveDate::parse_from_str(fecha, "%d-%m-%Y").expect("fecha validada");
    let montos = repartir_cuotas(total_con_interes(total, interes), cuotas);

    if montos.iter().any(|monto| *monto <= 0.0) {
        return Err(rusqlite::Error::InvalidParameterName(
            "El total es demasiado chico para esa cantidad de cuotas".to_string(),
        ));
    }

    let tx = conn.unchecked_transaction()?;

    tx.execute(
        "INSERT INTO compras_cuotas (descripcion, total, interes, cuotas) VALUES (?1, ?2, ?3, ?4)",
        (descripcion, total, interes, cuotas),
    )?;
    let compra_id = tx.last_insert_rowid();

    for (indice, monto) in montos.into_iter().enumerate() {
        let fecha_cuota = inicio
            .checked_add_months(chrono::Months::new(indice as u32))
            .ok_or_else(|| rusqlite::Error::InvalidParameterName("Fecha fuera de rango".to_string()))?;

        tx.execute(
            "
            INSERT INTO gastos
            (descripcion, monto, fecha, categoria_id, persona_id, compra_id, numero_cuota)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ",
            (
                format!("{descripcion} ({}/{cuotas})", indice + 1),
                monto,
                fecha_cuota.format("%d-%m-%Y").to_string(),
                categoria_id,
                persona_id,
                compra_id,
                indice as u32 + 1,
            ),
        )?;
    }

    tx.commit()
}

/// Elimina la compra y, en cascada, todas sus cuotas.
pub fn eliminar_compra(conn: &Connection, compra_id: i32) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM compras_cuotas WHERE id = ?1", [compra_id])?;

    Ok(())
}

pub fn eliminar_gasto(conn: &Connection, id: i32) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM gastos WHERE id = ?1",
        [id],
        )?;

    Ok(())
}

pub fn actualizar_gasto(
    conn: &Connection,
    id: i32,
    descripcion: &str,
    monto: f64,
    fecha: &str,
    categoria_id: i32,
    persona_id: i32,
) -> rusqlite::Result<()> {
    validar_datos_gasto(monto, fecha)?;

    conn.execute(
        "
        UPDATE gastos
        SET
            descripcion = ?1,
            monto = ?2,
            fecha = ?3,
            categoria_id = ?4,
            persona_id = ?5
        WHERE id = ?6
        ",
        (
            descripcion,
            monto,
            fecha,
            categoria_id,
            persona_id,
            id,
        ),
    )?;

    Ok(())
}

fn validar_datos_gasto(monto: f64, fecha: &str) -> rusqlite::Result<()> {
    if !monto.is_finite() || monto <= 0.0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "El monto debe ser finito y mayor a cero".to_string(),
        ));
    }

    NaiveDate::parse_from_str(fecha, "%d-%m-%Y").map_err(|_| {
        rusqlite::Error::InvalidParameterName(
            "La fecha debe tener el formato DD-MM-AAAA y ser válida".to_string(),
        )
    })?;

    Ok(())
}

pub fn obtener_gastos_detalle(conn: &Connection) -> rusqlite::Result<Vec<GastoDetalle>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            gastos.id,
            gastos.descripcion,
            gastos.monto,
            gastos.fecha,
            categorias.nombre,
            personas.nombre,
            gastos.compra_id
        FROM gastos
        JOIN categorias
            ON gastos.categoria_id = categorias.id
        JOIN personas
            ON gastos.persona_id = personas.id
        "
        )?;

    let gastos = stmt
        .query_map([], |row| {
            Ok(GastoDetalle {
                id: row.get(0)?,
                descripcion: row.get(1)?,
                monto: row.get(2)?,
                fecha: row.get(3)?,
                categoria: row.get(4)?,
                persona: row.get(5)?,
                compra_id: row.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(gastos)
}

pub fn obtener_total_mes(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<f64> {
    let mut stmt = conn.prepare(
        "
        SELECT COALESCE(SUM(monto), 0)
        FROM gastos
        WHERE CAST(substr(fecha, 4, 2) AS INTEGER) = ?1
        AND CAST(substr(fecha, 7, 4) AS INTEGER) = ?2
        "
    )?;

    let total = stmt.query_row((mes, anio), |row| row.get(0))?;

    Ok(total)
}

pub fn obtener_mayor_gasto_mes(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<Option<GastoDetalle>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            gastos.id,
            gastos.descripcion,
            gastos.monto,
            gastos.fecha,
            categorias.nombre,
            personas.nombre,
            gastos.compra_id
        FROM gastos
        JOIN categorias
            ON gastos.categoria_id = categorias.id
        JOIN personas
            ON gastos.persona_id = personas.id
        WHERE CAST(substr(gastos.fecha, 4, 2) AS INTEGER) = ?1
        AND CAST(substr(gastos.fecha, 7, 4) AS INTEGER) = ?2
        ORDER BY gastos.monto DESC
        LIMIT 1
        "
    )?;

    let mut filas = stmt.query((mes, anio))?;

    if let Some(row) = filas.next()? {
        Ok(Some(GastoDetalle {
            id: row.get(0)?,
            descripcion: row.get(1)?,
            monto: row.get(2)?,
            fecha: row.get(3)?,
            categoria: row.get(4)?,
            persona: row.get(5)?,
            compra_id: row.get(6)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn obtener_totales_mensuales(
    conn: &Connection,
) -> rusqlite::Result<Vec<TotalMensual>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            CAST(substr(fecha, 4, 2) AS INTEGER) AS mes,
            CAST(substr(fecha, 7, 4) AS INTEGER) AS anio,
            SUM(monto) AS total
        FROM gastos
        GROUP BY anio, mes
        ORDER BY anio, mes
        "
    )?;

    let totales = stmt
        .query_map([], |row| {
            Ok(TotalMensual {
                mes: row.get(0)?,
                anio: row.get(1)?,
                total: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(totales)
}

pub fn guardar_ingreso(
    conn: &Connection,
    mes: u32,
    anio: i32,
    monto: f64,
) -> rusqlite::Result<()> {
    if !monto.is_finite() || monto < 0.0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "El ingreso debe ser finito y no puede ser negativo".to_string(),
        ));
    }

    conn.execute(
        "
        INSERT INTO ingresos (mes, anio, monto)
        VALUES (?1, ?2, ?3)
        ON CONFLICT (anio, mes) DO UPDATE SET monto = excluded.monto
        ",
        (mes, anio, monto),
    )?;

    Ok(())
}

pub fn eliminar_ingreso(conn: &Connection, mes: u32, anio: i32) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM ingresos WHERE mes = ?1 AND anio = ?2",
        (mes, anio),
    )?;

    Ok(())
}

/// Ingresos cargados, del más antiguo al más reciente.
pub fn obtener_ingresos(conn: &Connection) -> rusqlite::Result<Vec<IngresoMensual>> {
    let mut stmt = conn.prepare("SELECT mes, anio, monto FROM ingresos ORDER BY anio, mes")?;

    let ingresos = stmt
        .query_map([], |row| {
            Ok(IngresoMensual {
                mes: row.get(0)?,
                anio: row.get(1)?,
                monto: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(ingresos)
}

pub fn obtener_gastos_por_categoria(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<Vec<GastoPorCategoria>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            categorias.nombre,
            SUM(gastos.monto) AS total
        FROM gastos
        JOIN categorias
            ON gastos.categoria_id = categorias.id
        WHERE
            CAST(substr(gastos.fecha, 4, 2) AS INTEGER) = ?1
            AND CAST(substr(gastos.fecha, 7, 4) AS INTEGER) = ?2
        GROUP BY categorias.id, categorias.nombre
        ORDER BY total DESC
        "
    )?;

    let gastos = stmt
        .query_map((mes, anio), |row| {
            Ok(GastoPorCategoria {
                categoria: row.get(0)?,
                total: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(gastos)
}

pub fn obtener_gastos_por_persona(
    conn: &Connection,
    mes: u32,
    anio: i32,
) -> rusqlite::Result<Vec<GastoPorPersona>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            personas.nombre,
            SUM(gastos.monto) AS total
        FROM gastos
        JOIN personas
            ON gastos.persona_id = personas.id
        WHERE
            CAST(substr(gastos.fecha, 4, 2) AS INTEGER) = ?1
            AND CAST(substr(gastos.fecha, 7, 4) AS INTEGER) = ?2
        GROUP BY personas.id, personas.nombre
        ORDER BY total DESC
        "
    )?;

    let gastos = stmt
        .query_map((mes, anio), |row| {
            Ok(GastoPorPersona {
                persona: row.get(0)?,
                total: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(gastos)
}

// --------------------------------------------------
// Gastos recurrentes
// --------------------------------------------------

/// Cuántos meses atrasados se proponen como máximo por recurrente.
const MAX_MESES_PENDIENTES: usize = 24;

/// Registra un recurrente que se propone a partir del período `desde`.
pub fn agregar_recurrente(
    conn: &Connection,
    descripcion: &str,
    monto: f64,
    dia: u32,
    categoria_id: i32,
    persona_id: i32,
    desde: (u32, i32),
) -> rusqlite::Result<()> {
    if !monto.is_finite() || monto <= 0.0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "El monto debe ser finito y mayor a cero".to_string(),
        ));
    }

    if descripcion.trim().is_empty() {
        return Err(rusqlite::Error::InvalidParameterName(
            "La descripción es obligatoria".to_string(),
        ));
    }

    if !(1..=31).contains(&dia) {
        return Err(rusqlite::Error::InvalidParameterName(
            "El día debe estar entre 1 y 31".to_string(),
        ));
    }

    let (ultimo_mes, ultimo_anio) = periodo_anterior(desde.0, desde.1);

    conn.execute(
        "
        INSERT INTO recurrentes
        (descripcion, monto, dia, categoria_id, persona_id, ultimo_mes, ultimo_anio)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ",
        (descripcion.trim(), monto, dia, categoria_id, persona_id, ultimo_mes, ultimo_anio),
    )?;

    Ok(())
}

pub fn obtener_recurrentes(conn: &Connection) -> rusqlite::Result<Vec<Recurrente>> {
    let mut stmt = conn.prepare(
        "
        SELECT
            recurrentes.id, recurrentes.descripcion, recurrentes.monto, recurrentes.dia,
            recurrentes.categoria_id, categorias.nombre,
            recurrentes.persona_id, personas.nombre,
            recurrentes.activo, recurrentes.ultimo_mes, recurrentes.ultimo_anio
        FROM recurrentes
        JOIN categorias ON recurrentes.categoria_id = categorias.id
        JOIN personas ON recurrentes.persona_id = personas.id
        ORDER BY recurrentes.dia, recurrentes.descripcion
        ",
    )?;

    let recurrentes = stmt
        .query_map([], |row| {
            Ok(Recurrente {
                id: row.get(0)?,
                descripcion: row.get(1)?,
                monto: row.get(2)?,
                dia: row.get(3)?,
                categoria_id: row.get(4)?,
                categoria: row.get(5)?,
                persona_id: row.get(6)?,
                persona: row.get(7)?,
                activo: row.get(8)?,
                ultimo_mes: row.get(9)?,
                ultimo_anio: row.get(10)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(recurrentes)
}

/// Pausa o reanuda un recurrente. Al reanudar, los meses en pausa no se proponen.
pub fn cambiar_activo_recurrente(
    conn: &Connection,
    id: i32,
    activo: bool,
    hoy: NaiveDate,
) -> rusqlite::Result<()> {
    use chrono::Datelike;

    if activo {
        let (mes, anio) = periodo_anterior(hoy.month(), hoy.year());
        conn.execute(
            "
            UPDATE recurrentes SET activo = 1, ultimo_mes = ?2, ultimo_anio = ?3
            WHERE id = ?1 AND (ultimo_anio * 12 + ultimo_mes) < (?3 * 12 + ?2)
            ",
            (id, mes, anio),
        )?;
    }

    conn.execute("UPDATE recurrentes SET activo = ?2 WHERE id = ?1", (id, activo))?;

    Ok(())
}

pub fn eliminar_recurrente(conn: &Connection, id: i32) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM recurrentes WHERE id = ?1", [id])?;

    Ok(())
}

/// Los períodos, hasta el de `hoy` inclusive, en que cada recurrente activo
/// todavía no se cargó ni se omitió.
pub fn obtener_datos_recurrentes(conn: &Connection) -> rusqlite::Result<DatosRecurrentes> {
    let resueltos = conn
        .prepare("SELECT recurrente_id, mes, anio FROM recurrentes_resueltos")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(DatosRecurrentes { recurrentes: obtener_recurrentes(conn)?, resueltos })
}

/// Los períodos, hasta el de `hoy` inclusive, en que cada recurrente activo
/// todavía no se cargó ni se omitió.
pub fn calcular_pendientes(datos: &DatosRecurrentes, hoy: NaiveDate) -> Vec<RecurrentePendiente> {
    use chrono::Datelike;

    let actual = (hoy.year(), hoy.month());
    let mut pendientes = Vec::new();

    for recurrente in &datos.recurrentes {
        let mut periodos = Vec::new();
        let (mut mes, mut anio) = periodo_siguiente(recurrente.ultimo_mes, recurrente.ultimo_anio);

        while (anio, mes) <= actual {
            if datos.esta_previsto(recurrente, mes, anio) {
                periodos.push((mes, anio));
            }
            (mes, anio) = periodo_siguiente(mes, anio);
        }

        // Tras mucho tiempo sin abrir la app, solo se proponen los meses más recientes.
        let omitidos = periodos.len().saturating_sub(MAX_MESES_PENDIENTES);

        pendientes.extend(periodos.into_iter().skip(omitidos).map(|(mes, anio)| RecurrentePendiente {
            recurrente: recurrente.clone(),
            mes,
            anio,
        }));
    }

    pendientes.sort_by_key(|pendiente| (pendiente.anio, pendiente.mes, pendiente.recurrente.dia));

    pendientes
}

#[cfg(test)]
pub fn obtener_recurrentes_pendientes(
    conn: &Connection,
    hoy: NaiveDate,
) -> rusqlite::Result<Vec<RecurrentePendiente>> {
    Ok(calcular_pendientes(&obtener_datos_recurrentes(conn)?, hoy))
}

/// Fecha del recurrente en un período; si el día no existe, el último del mes.
pub fn fecha_recurrente(dia: u32, mes: u32, anio: i32) -> Option<NaiveDate> {
    (1..=dia).rev().find_map(|dia| NaiveDate::from_ymd_opt(anio, mes, dia))
}

/// Carga los pendientes con `Some(monto)` y omite los que tienen `None`.
/// En ambos casos el período queda resuelto y no se vuelve a proponer.
pub fn resolver_recurrentes(
    conn: &Connection,
    decisiones: &[(RecurrentePendiente, Option<f64>)],
) -> rusqlite::Result<()> {
    let tx = conn.unchecked_transaction()?;

    for (pendiente, monto) in decisiones {
        let recurrente = &pendiente.recurrente;

        if let Some(monto) = monto {
            let fecha = fecha_recurrente(recurrente.dia, pendiente.mes, pendiente.anio)
                .ok_or_else(|| rusqlite::Error::InvalidParameterName("Fecha inválida".to_string()))?
                .format("%d-%m-%Y")
                .to_string();

            validar_datos_gasto(*monto, &fecha)?;

            tx.execute(
                "
                INSERT INTO gastos
                (descripcion, monto, fecha, categoria_id, persona_id, recurrente_id)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ",
                (
                    &recurrente.descripcion,
                    monto,
                    fecha,
                    recurrente.categoria_id,
                    recurrente.persona_id,
                    recurrente.id,
                ),
            )?;
        }

        // Cada período se resuelve por separado: cargar uno futuro no omite los anteriores.
        tx.execute(
            "INSERT OR IGNORE INTO recurrentes_resueltos (recurrente_id, mes, anio) VALUES (?1, ?2, ?3)",
            (recurrente.id, pendiente.mes, pendiente.anio),
        )?;
    }

    tx.commit()
}

pub fn obtener_configuracion(
    conn: &Connection,
) -> rusqlite::Result<Configuracion> {
    let mut stmt = conn.prepare(
        "
        SELECT mes_default, anio_default
        FROM configuracion
        WHERE id = 1
        "
    )?;

    stmt.query_row([], |row| {
        Ok(Configuracion {
            mes_default: row.get(0)?,
            anio_default: row.get(1)?,
        })
    })
}

pub fn actualizar_configuracion(
    conn: &Connection,
    mes_default: u32,
    anio_default: i32,
) -> rusqlite::Result<()> {
    conn.execute(
        "
        UPDATE configuracion
        SET
            mes_default = ?1,
            anio_default = ?2
        WHERE id = 1
        ",
        (mes_default, anio_default),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        agregar_recurrente, cambiar_activo_recurrente, eliminar_recurrente, obtener_recurrentes,
        obtener_recurrentes_pendientes, resolver_recurrentes,
        agregar_gasto_en_cuotas, eliminar_compra, repartir_cuotas, total_con_interes,
        agregar_categoria, agregar_gasto, eliminar_categoria, eliminar_ingreso, guardar_ingreso,
        obtener_categorias, obtener_gastos_detalle, obtener_ingresos,
    };
    use crate::models::{IngresoMensual, RecurrentePendiente};
    use chrono::NaiveDate;
    use rusqlite::Connection;

    fn conexion() -> Connection {
        let conexion = Connection::open_in_memory().unwrap();
        crate::database::inicializar_db(&conexion).unwrap();
        conexion
    }

    #[test]
    fn rechaza_montos_no_finitos_y_fechas_invalidas() {
        let conexion = conexion();

        assert!(agregar_gasto(&conexion, "Prueba", f64::NAN, "01-01-2026", 1, 1).is_err());
        assert!(agregar_gasto(&conexion, "Prueba", 10.0, "31-02-2026", 1, 1).is_err());
        assert!(agregar_gasto(&conexion, "Prueba", 10.0, "29-02-2024", 1, 1).is_ok());
    }

    #[test]
    fn reparte_las_cuotas_sin_perder_centavos() {
        assert_eq!(repartir_cuotas(100.0, 3), vec![33.33, 33.33, 33.34]);
        assert_eq!(repartir_cuotas(200.0, 3), vec![66.67, 66.67, 66.66]);
        assert_eq!(total_con_interes(100.0, 10.0), 110.0);
    }

    #[test]
    fn una_compra_en_cuotas_genera_un_gasto_por_mes() {
        let conexion = conexion();
        agregar_gasto_en_cuotas(&conexion, "Heladera", 100.0, 10.0, 3, "31-01-2026", 1, 1).unwrap();

        let mut gastos = obtener_gastos_detalle(&conexion).unwrap();
        gastos.sort_by_key(|gasto| gasto.id);

        let resumen: Vec<_> = gastos
            .iter()
            .map(|gasto| (gasto.descripcion.as_str(), gasto.fecha.as_str(), gasto.monto))
            .collect();
        assert_eq!(resumen, vec![
            ("Heladera (1/3)", "31-01-2026", 36.67),
            ("Heladera (2/3)", "28-02-2026", 36.67),
            ("Heladera (3/3)", "31-03-2026", 36.66),
        ]);

        let compra = gastos[0].compra_id.unwrap();
        assert!(gastos.iter().all(|gasto| gasto.compra_id == Some(compra)));

        eliminar_compra(&conexion, compra).unwrap();
        assert!(obtener_gastos_detalle(&conexion).unwrap().is_empty());
    }

    #[test]
    fn rechaza_compras_en_cuotas_invalidas() {
        let conexion = conexion();
        assert!(agregar_gasto_en_cuotas(&conexion, "X", 100.0, 0.0, 1, "01-01-2026", 1, 1).is_err());
        assert!(agregar_gasto_en_cuotas(&conexion, "X", 100.0, -5.0, 3, "01-01-2026", 1, 1).is_err());
        assert!(agregar_gasto_en_cuotas(&conexion, "X", 0.01, 0.0, 3, "01-01-2026", 1, 1).is_err());
        assert!(obtener_gastos_detalle(&conexion).unwrap().is_empty());
    }

    #[test]
    fn propone_cada_mes_pendiente_hasta_el_actual() {
        let conexion = conexion();
        let hoy = NaiveDate::from_ymd_opt(2026, 3, 10).unwrap();
        agregar_recurrente(&conexion, "Alquiler", 500.0, 31, 1, 1, (1, 2026)).unwrap();

        let pendientes = obtener_recurrentes_pendientes(&conexion, hoy).unwrap();
        let periodos: Vec<_> = pendientes.iter().map(|pendiente| (pendiente.mes, pendiente.anio)).collect();
        assert_eq!(periodos, vec![(1, 2026), (2, 2026), (3, 2026)]);

        // Enero se carga, febrero con otro monto y marzo se omite.
        resolver_recurrentes(&conexion, &[
            (pendientes[0].clone(), Some(500.0)),
            (pendientes[1].clone(), Some(550.0)),
            (pendientes[2].clone(), None),
        ])
        .unwrap();

        let mut gastos: Vec<_> = obtener_gastos_detalle(&conexion)
            .unwrap()
            .into_iter()
            .map(|gasto| (gasto.fecha, gasto.monto))
            .collect();
        gastos.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(gastos, vec![("28-02-2026".to_string(), 550.0), ("31-01-2026".to_string(), 500.0)]);

        assert!(obtener_recurrentes_pendientes(&conexion, hoy).unwrap().is_empty());

        let abril = NaiveDate::from_ymd_opt(2026, 4, 1).unwrap();
        assert_eq!(obtener_recurrentes_pendientes(&conexion, abril).unwrap().len(), 1);
    }

    #[test]
    fn cargar_un_mes_futuro_no_omite_los_anteriores() {
        let conexion = conexion();
        let hoy = NaiveDate::from_ymd_opt(2026, 1, 10).unwrap();
        agregar_recurrente(&conexion, "Internet", 20.0, 15, 1, 1, (1, 2026)).unwrap();

        let datos = super::obtener_datos_recurrentes(&conexion).unwrap();
        let recurrente = datos.recurrentes[0].clone();
        assert!(datos.esta_previsto(&recurrente, 3, 2026));
        assert!(!datos.esta_previsto(&recurrente, 12, 2025));

        let marzo = RecurrentePendiente { recurrente: recurrente.clone(), mes: 3, anio: 2026 };
        resolver_recurrentes(&conexion, &[(marzo, Some(20.0))]).unwrap();

        let datos = super::obtener_datos_recurrentes(&conexion).unwrap();
        assert!(!datos.esta_previsto(&recurrente, 3, 2026));
        assert!(datos.esta_previsto(&recurrente, 2, 2026));
        assert_eq!(super::calcular_pendientes(&datos, hoy).len(), 1);
        assert_eq!(datos.previstos(4, 2026).count(), 1);
    }

    #[test]
    fn los_recurrentes_en_pausa_no_se_proponen() {
        let conexion = conexion();
        let hoy = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        agregar_recurrente(&conexion, "Gimnasio", 30.0, 5, 1, 1, (1, 2026)).unwrap();
        let id = obtener_recurrentes(&conexion).unwrap()[0].id;

        cambiar_activo_recurrente(&conexion, id, false, hoy).unwrap();
        assert!(obtener_recurrentes_pendientes(&conexion, hoy).unwrap().is_empty());

        // Al reanudar solo se propone el mes actual.
        cambiar_activo_recurrente(&conexion, id, true, hoy).unwrap();
        let pendientes = obtener_recurrentes_pendientes(&conexion, hoy).unwrap();
        assert_eq!(pendientes.iter().map(|p| (p.mes, p.anio)).collect::<Vec<_>>(), vec![(6, 2026)]);

        eliminar_recurrente(&conexion, id).unwrap();
        assert!(obtener_recurrentes(&conexion).unwrap().is_empty());
    }

    #[test]
    fn eliminar_un_recurrente_conserva_sus_gastos() {
        let conexion = conexion();
        let hoy = NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();
        agregar_recurrente(&conexion, "Luz", 40.0, 10, 1, 1, (1, 2026)).unwrap();
        let pendientes = obtener_recurrentes_pendientes(&conexion, hoy).unwrap();
        resolver_recurrentes(&conexion, &[(pendientes[0].clone(), Some(40.0))]).unwrap();

        eliminar_recurrente(&conexion, pendientes[0].recurrente.id).unwrap();
        assert_eq!(obtener_gastos_detalle(&conexion).unwrap().len(), 1);
    }

    #[test]
    fn guarda_un_solo_ingreso_por_mes() {
        let conexion = conexion();
        guardar_ingreso(&conexion, 3, 2026, 100.0).unwrap();
        guardar_ingreso(&conexion, 12, 2025, 80.0).unwrap();
        guardar_ingreso(&conexion, 3, 2026, 150.0).unwrap();
        assert!(guardar_ingreso(&conexion, 4, 2026, -1.0).is_err());
        assert!(guardar_ingreso(&conexion, 4, 2026, f64::NAN).is_err());

        assert_eq!(obtener_ingresos(&conexion).unwrap(), vec![
            IngresoMensual { mes: 12, anio: 2025, monto: 80.0 },
            IngresoMensual { mes: 3, anio: 2026, monto: 150.0 },
        ]);

        eliminar_ingreso(&conexion, 3, 2026).unwrap();
        assert_eq!(obtener_ingresos(&conexion).unwrap().len(), 1);
    }

    #[test]
    fn eliminar_categoria_reasigna_sus_gastos() {
        let conexion = conexion();
        agregar_categoria(&conexion, "Comida").unwrap();
        let id = obtener_categorias(&conexion)
            .unwrap()
            .into_iter()
            .find(|categoria| categoria.nombre == "Comida")
            .unwrap()
            .id;
        agregar_gasto(&conexion, "Pan", 10.0, "01-01-2026", id, 1).unwrap();

        eliminar_categoria(&conexion, id).unwrap();

        let gastos = obtener_gastos_detalle(&conexion).unwrap();
        assert_eq!(gastos.len(), 1);
        assert_eq!(gastos[0].categoria, "Sin Categoria");
    }
}
