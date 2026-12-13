#[derive(Clone, Debug, Default)]
pub struct Client {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub email: String,
}

#[derive(Clone, Debug, Default)]
pub struct Car {
    pub id: i64,
    pub client_id: i64,
    pub brand: String,
    pub model: String,
    pub year: i32,
    pub reg_number: String,
}

#[derive(Clone, Debug, Default)]
pub struct ServiceJob {
    pub id: i64,
    pub car_id: i64,
    pub date: String,
    pub description: String,
    pub cost_cents: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Clients,
    Cars,
    Jobs,
}
