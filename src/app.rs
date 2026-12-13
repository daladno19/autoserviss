use crate::database::Database;
use crate::models::{Car, Client, ServiceJob, Tab};
use chrono::{Datelike, Local};
use eframe::egui;

// The application keeps a list of database records and a separate form
// for each screen. Editing a form does not change the database until Save.
pub struct RegistryApp {
    db: Database,
    clients: Vec<Client>,
    cars: Vec<Car>,
    jobs: Vec<ServiceJob>,
    tab: Tab,
    search: String,
    car_filter: i64,
    client_form: Client,
    car_form: Car,
    job_form: ServiceJob,
    year_input: String,
    cost_input: String,
    message: String,
    confirm_delete: bool,
}

impl RegistryApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
        visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
        visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
        visuals.window_corner_radius = egui::CornerRadius::ZERO;
        cc.egui_ctx.set_visuals(visuals);

        let mut app = Self {
            db: Database::open("autoserviss.db").expect("Cannot open database"),
            clients: Vec::new(),
            cars: Vec::new(),
            jobs: Vec::new(),
            tab: Tab::Clients,
            search: String::new(),
            car_filter: 0,
            client_form: Client::default(),
            car_form: Car::default(),
            job_form: ServiceJob::default(),
            year_input: Local::now().year().to_string(),
            cost_input: "0.00".to_string(),
            message: String::new(),
            confirm_delete: false,
        };
        app.job_form.date = Local::now().format("%Y-%m-%d").to_string();
        app.reload();
        app
    }

    fn reload(&mut self) {
        match self.db.clients() {
            Ok(records) => self.clients = records,
            Err(error) => self.message = error.to_string(),
        }
        match self.db.cars() {
            Ok(records) => self.cars = records,
            Err(error) => self.message = error.to_string(),
        }
        match self.db.jobs() {
            Ok(records) => self.jobs = records,
            Err(error) => self.message = error.to_string(),
        }
    }

    fn client_name(&self, id: i64) -> String {
        for client in &self.clients {
            if client.id == id {
                return format!("{} {}", client.first_name, client.last_name);
            }
        }
        "Nav izvēlēts".to_string()
    }

    fn car_name(&self, id: i64) -> String {
        for car in &self.cars {
            if car.id == id {
                return car.reg_number.clone();
            }
        }
        "Nav izvēlēts".to_string()
    }

    fn saved(&mut self, result: rusqlite::Result<()>) {
        match result {
            Ok(()) => {
                self.message = "Ieraksts saglabāts.".to_string();
                self.clear_form();
                self.reload();
            }
            Err(error) => self.message = format!("Datubāzes kļūda: {error}"),
        }
    }

    fn clear_form(&mut self) {
        self.confirm_delete = false;
        match self.tab {
            Tab::Clients => self.client_form = Client::default(),
            Tab::Cars => {
                self.car_form = Car::default();
                self.year_input = Local::now().year().to_string();
            }
            Tab::Jobs => {
                self.job_form = ServiceJob::default();
                self.job_form.car_id = self.car_filter;
                self.job_form.date = Local::now().format("%Y-%m-%d").to_string();
                self.cost_input = "0.00".to_string();
            }
        }
    }

    fn delete_record(&mut self, ui: &mut egui::Ui, id: i64) {
        if id == 0 {
            return;
        }
        if ui.button("Dzēst").clicked() {
            self.confirm_delete = true;
        }
        if self.confirm_delete {
            ui.label("Vai tiešām dzēst ierakstu?");
            if ui.button("Jā, dzēst").clicked() {
                self.confirm_delete = false;
                match self.db.delete(self.tab, id) {
                    Ok(()) => {
                        self.clear_form();
                        self.reload();
                        if self.tab == Tab::Cars {
                            self.car_filter = 0;
                            self.job_form = ServiceJob::default();
                            self.job_form.date = Local::now().format("%Y-%m-%d").to_string();
                        }
                        self.message = "Ieraksts dzēsts.".to_string();
                    }
                    Err(error) => self.message = format!("Dzēšana neizdevās: {error}"),
                }
            }
            if ui.button("Atcelt").clicked() {
                self.confirm_delete = false;
            }
        }
    }

    fn clients_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Klienti");
        if self.client_form.id == 0 {
            ui.label("Jauns ieraksts");
        } else {
            ui.label(format!("Labot ierakstu ID: {}", self.client_form.id));
        }
        if ui.button("Jauns klients").clicked() {
            self.clear_form();
        }
        ui.label("Vārds");
        ui.text_edit_singleline(&mut self.client_form.first_name);
        ui.label("Uzvārds");
        ui.text_edit_singleline(&mut self.client_form.last_name);
        ui.label("Tālrunis");
        ui.text_edit_singleline(&mut self.client_form.phone);
        ui.label("E-pasts");
        ui.text_edit_singleline(&mut self.client_form.email);
        if ui.button("Saglabāt").clicked() {
            self.save_client();
        }
        self.delete_record(ui, self.client_form.id);
        ui.separator();
        egui::Grid::new("clients").striped(true).show(ui, |ui| {
            ui.label("Vārds");
            ui.label("Uzvārds");
            ui.label("Tālrunis");
            ui.label("E-pasts");
            ui.label("");
            ui.end_row();
            for client in &self.clients {
                ui.label(&client.first_name);
                ui.label(&client.last_name);
                ui.label(&client.phone);
                ui.label(&client.email);
                if ui.button("Labot").clicked() {
                    self.client_form = client.clone();
                    self.confirm_delete = false;
                }
                ui.end_row();
            }
        });
    }

    fn save_client(&mut self) {
        let client = &mut self.client_form;
        client.first_name = client.first_name.trim().to_string();
        client.last_name = client.last_name.trim().to_string();
        if client.first_name.is_empty() || client.last_name.is_empty() {
            self.message = "Vārds un uzvārds ir obligāti.".to_string();
            return;
        }
        let result = self.db.save_client(client);
        self.saved(result);
    }

    fn cars_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Automašīnas");
        if self.car_form.id == 0 {
            ui.label("Jauns ieraksts");
        } else {
            ui.label(format!("Labot ierakstu ID: {}", self.car_form.id));
        }
        if ui.button("Jauna automašīna").clicked() {
            self.clear_form();
        }
        ui.label("Marka");
        ui.text_edit_singleline(&mut self.car_form.brand);
        ui.label("Modelis");
        ui.text_edit_singleline(&mut self.car_form.model);
        ui.label("Izlaiduma gads");
        ui.text_edit_singleline(&mut self.year_input);
        ui.label("Reģistrācijas numurs");
        ui.add(egui::TextEdit::singleline(&mut self.car_form.reg_number).char_limit(10));
        ui.label("Īpašnieks");
        egui::ComboBox::from_id_salt("owner")
            .selected_text(self.client_name(self.car_form.client_id))
            .show_ui(ui, |ui| {
                for client in &self.clients {
                    let name = format!("{} {}", client.first_name, client.last_name);
                    ui.selectable_value(&mut self.car_form.client_id, client.id, name);
                }
            });
        if ui.button("Saglabāt").clicked() {
            self.save_car();
        }
        self.delete_record(ui, self.car_form.id);
        ui.separator();
        ui.label("Meklēt pēc īpašnieka vai reģistrācijas numura");
        ui.text_edit_singleline(&mut self.search);
        let search = self.search.to_lowercase();
        let mut history_id = 0;
        egui::Grid::new("cars").striped(true).show(ui, |ui| {
            ui.label("Numurs");
            ui.label("Marka");
            ui.label("Modelis");
            ui.label("Gads");
            ui.label("Īpašnieks");
            ui.label("");
            ui.label("");
            ui.end_row();
            for car in &self.cars {
                let owner = self.client_name(car.client_id);
                if !owner.to_lowercase().contains(&search)
                    && !car.reg_number.to_lowercase().contains(&search)
                {
                    continue;
                }
                ui.label(&car.reg_number);
                ui.label(&car.brand);
                ui.label(&car.model);
                ui.label(car.year.to_string());
                ui.label(owner);
                if ui.button("Labot").clicked() {
                    self.car_form = car.clone();
                    self.year_input = car.year.to_string();
                    self.confirm_delete = false;
                }
                if ui.button("Servisa vēsture").clicked() {
                    history_id = car.id;
                }
                ui.end_row();
            }
        });
        if history_id != 0 {
            self.tab = Tab::Jobs;
            self.car_filter = history_id;
            self.clear_form();
        }
    }

    fn save_car(&mut self) {
        let result = self.validate_car();
        if let Err(message) = result {
            self.message = message;
            return;
        }
        let result = self.db.save_car(&self.car_form);
        self.saved(result);
    }

    fn validate_car(&mut self) -> Result<(), String> {
        let car = &mut self.car_form;
        car.brand = crate::validation::required(&car.brand, "Marka")?;
        car.model = crate::validation::required(&car.model, "Modelis")?;
        car.year = crate::validation::year(&self.year_input)?;
        car.reg_number = crate::validation::registration(&car.reg_number)?;
        if car.client_id == 0 {
            return Err("Izvēlieties īpašnieku.".to_string());
        }
        Ok(())
    }

    fn jobs_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Servisa darbi");
        if self.job_form.id == 0 {
            ui.label("Jauns ieraksts");
        } else {
            ui.label(format!("Labot ierakstu ID: {}", self.job_form.id));
        }
        if ui.button("Jauns servisa darbs").clicked() {
            self.clear_form();
        }
        ui.label("Automašīna");
        egui::ComboBox::from_id_salt("job_car")
            .selected_text(self.car_name(self.job_form.car_id))
            .show_ui(ui, |ui| {
                for car in &self.cars {
                    ui.selectable_value(&mut self.job_form.car_id, car.id, car.reg_number.as_str());
                }
            });
        ui.label("Datums (GGGG-MM-DD)");
        ui.text_edit_singleline(&mut self.job_form.date);
        ui.label("Darba apraksts");
        ui.text_edit_multiline(&mut self.job_form.description);
        ui.label("Izmaksas (EUR)");
        ui.text_edit_singleline(&mut self.cost_input);
        if ui.button("Saglabāt").clicked() {
            self.save_job();
        }
        self.delete_record(ui, self.job_form.id);
        ui.separator();
        ui.label("Atlasīt pēc automašīnas");
        let filter_name = if self.car_filter == 0 {
            "Visas automašīnas".to_string()
        } else {
            self.car_name(self.car_filter)
        };
        egui::ComboBox::from_id_salt("filter")
            .selected_text(filter_name)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.car_filter, 0, "Visas automašīnas");
                for car in &self.cars {
                    ui.selectable_value(&mut self.car_filter, car.id, car.reg_number.as_str());
                }
            });
        egui::Grid::new("jobs").striped(true).show(ui, |ui| {
            ui.label("Datums");
            ui.label("Auto");
            ui.label("Apraksts");
            ui.label("EUR");
            ui.label("");
            ui.end_row();
            for job in &self.jobs {
                if self.car_filter != 0 && job.car_id != self.car_filter {
                    continue;
                }
                ui.label(&job.date);
                ui.label(self.car_name(job.car_id));
                ui.label(&job.description);
                ui.label(crate::validation::money(job.cost_cents));
                if ui.button("Labot").clicked() {
                    self.job_form = job.clone();
                    self.cost_input = crate::validation::money(job.cost_cents);
                    self.confirm_delete = false;
                }
                ui.end_row();
            }
        });
    }

    fn save_job(&mut self) {
        if let Err(message) = self.validate_job() {
            self.message = message;
            return;
        }
        let result = self.db.save_job(&self.job_form);
        self.saved(result);
    }

    fn validate_job(&mut self) -> Result<(), String> {
        let job = &mut self.job_form;
        job.description = crate::validation::required(&job.description, "Darba apraksts")?;
        job.date = crate::validation::date(&job.date)?;
        job.cost_cents = crate::validation::cost(&self.cost_input)?;
        if job.car_id == 0 {
            return Err("Izvēlieties automašīnu.".to_string());
        }
        Ok(())
    }
}

impl eframe::App for RegistryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("navigation").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let previous_tab = self.tab;
                ui.selectable_value(&mut self.tab, Tab::Clients, "Klienti");
                ui.selectable_value(&mut self.tab, Tab::Cars, "Automašīnas");
                ui.selectable_value(&mut self.tab, Tab::Jobs, "Servisa darbi");
                if previous_tab != self.tab {
                    self.confirm_delete = false;
                    self.message.clear();
                }
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.label(&self.message);
            ui.label("Datubāze: autoserviss.db");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both().show(ui, |ui| match self.tab {
                Tab::Clients => self.clients_screen(ui),
                Tab::Cars => self.cars_screen(ui),
                Tab::Jobs => self.jobs_screen(ui),
            });
        });
    }
}
