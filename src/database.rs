use crate::models::{Car, Client, ServiceJob, Tab};
use rusqlite::{params, Connection, Result};
use std::path::Path;

pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let connection = Connection::open(path)?;
        connection.execute_batch(include_str!("schema.sql"))?;
        Ok(Self { connection })
    }

    pub fn clients(&self) -> Result<Vec<Client>> {
        let mut statement = self.connection.prepare(
            "SELECT id, first_name, last_name, phone, email
             FROM clients ORDER BY last_name, first_name, id",
        )?;
        let mut rows = statement.query([])?;
        let mut records = Vec::new();
        while let Some(row) = rows.next()? {
            let record = Client {
                id: row.get(0)?,
                first_name: row.get(1)?,
                last_name: row.get(2)?,
                phone: row.get(3)?,
                email: row.get(4)?,
            };
            records.push(record);
        }
        Ok(records)
    }

    // ID 0 means a new record; other IDs refer to existing rows.
    pub fn save_client(&self, client: &Client) -> Result<()> {
        if client.id == 0 {
            self.connection.execute(
                "INSERT INTO clients (first_name, last_name, phone, email)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    client.first_name,
                    client.last_name,
                    client.phone,
                    client.email
                ],
            )?;
        } else {
            self.connection.execute(
                "UPDATE clients SET first_name=?1, last_name=?2, phone=?3, email=?4
                 WHERE id=?5",
                params![
                    client.first_name,
                    client.last_name,
                    client.phone,
                    client.email,
                    client.id
                ],
            )?;
        }
        Ok(())
    }

    pub fn cars(&self) -> Result<Vec<Car>> {
        let mut statement = self.connection.prepare(
            "SELECT id, client_id, brand, model, year, reg_number
             FROM cars ORDER BY reg_number",
        )?;
        let mut rows = statement.query([])?;
        let mut records = Vec::new();
        while let Some(row) = rows.next()? {
            let record = Car {
                id: row.get(0)?,
                client_id: row.get(1)?,
                brand: row.get(2)?,
                model: row.get(3)?,
                year: row.get(4)?,
                reg_number: row.get(5)?,
            };
            records.push(record);
        }
        Ok(records)
    }

    // ID 0 means a new record; other IDs refer to existing rows.
    pub fn save_car(&self, car: &Car) -> Result<()> {
        if car.id == 0 {
            self.connection.execute(
                "INSERT INTO cars (client_id, brand, model, year, reg_number)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    car.client_id,
                    car.brand,
                    car.model,
                    car.year,
                    car.reg_number
                ],
            )?;
        } else {
            self.connection.execute(
                "UPDATE cars SET client_id=?1, brand=?2, model=?3, year=?4, reg_number=?5
                 WHERE id=?6",
                params![
                    car.client_id,
                    car.brand,
                    car.model,
                    car.year,
                    car.reg_number,
                    car.id
                ],
            )?;
        }
        Ok(())
    }

    pub fn jobs(&self) -> Result<Vec<ServiceJob>> {
        let mut statement = self.connection.prepare(
            "SELECT id, car_id, date, description, cost_cents
             FROM service_jobs ORDER BY date DESC, id DESC",
        )?;
        let mut rows = statement.query([])?;
        let mut records = Vec::new();
        while let Some(row) = rows.next()? {
            let record = ServiceJob {
                id: row.get(0)?,
                car_id: row.get(1)?,
                date: row.get(2)?,
                description: row.get(3)?,
                cost_cents: row.get(4)?,
            };
            records.push(record);
        }
        Ok(records)
    }

    // ID 0 means a new record; other IDs refer to existing rows.
    pub fn save_job(&self, job: &ServiceJob) -> Result<()> {
        if job.id == 0 {
            self.connection.execute(
                "INSERT INTO service_jobs (car_id, date, description, cost_cents)
                 VALUES (?1, ?2, ?3, ?4)",
                params![job.car_id, job.date, job.description, job.cost_cents],
            )?;
        } else {
            self.connection.execute(
                "UPDATE service_jobs SET car_id=?1, date=?2, description=?3, cost_cents=?4
                 WHERE id=?5",
                params![
                    job.car_id,
                    job.date,
                    job.description,
                    job.cost_cents,
                    job.id
                ],
            )?;
        }
        Ok(())
    }

    pub fn delete(&self, tab: Tab, id: i64) -> Result<()> {
        let sql = match tab {
            Tab::Clients => "DELETE FROM clients WHERE id=?1",
            Tab::Cars => "DELETE FROM cars WHERE id=?1",
            Tab::Jobs => "DELETE FROM service_jobs WHERE id=?1",
        };
        self.connection.execute(sql, [id])?;
        Ok(())
    }
}