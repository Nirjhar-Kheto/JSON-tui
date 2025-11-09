use std::collections::HashMap;

pub enum CurSc {
    Main,
    Editing,
    Exiting,
}

pub enum CurEd {
    Key,
    Value,
}

pub struct App {
    pub key_input: String,
    pub value_input: String,
    pub pairs: HashMap<String, String>,
    pub cur_sc: CurSc,
    pub cur_ed: Option<CurEd>,
}

impl App {
    pub fn new() -> App {
        App {
            key_input: String::new(),
            value_input: String::new(),
            pairs: HashMap::new(),
            cur_sc: CurSc::Main,
            cur_ed: None,
        }
    }

    pub fn save_key_value(&mut self) {
        self.pairs
            .insert(self.key_input.clone(), self.value_input.clone());

        self.key_input = String::new();
        self.value_input = String::new();
        self.cur_ed = None;
    }

    pub fn toggle_editing(&mut self) {
        self.cur_ed = if let Some(e) = &self.cur_ed {
            match e {
                CurEd::Key => Some(CurEd::Value),
                CurEd::Value => Some(CurEd::Key),
            } 
        } else {
            Some(CurEd::Key)
        }
    }

    pub fn print_json(&self) -> serde_json::Result<()> {
        let output = serde_json::to_string(&self.pairs)?;
        println!("{output}");
        Ok(())
    }
}

// ██████╗  █████╗ ████████╗ █████╗ ████████╗██╗   ██╗██╗
// ██╔══██╗██╔══██╗╚══██╔══╝██╔══██╗╚══██╔══╝██║   ██║██║
// ██████╔╝███████║   ██║   ███████║   ██║   ██║   ██║██║
// ██╔══██╗██╔══██║   ██║   ██╔══██║   ██║   ██║   ██║██║
// ██║  ██║██║  ██║   ██║   ██║  ██║   ██║   ╚██████╔╝██║
// ╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝   ╚═╝    ╚═════╝ ╚═╝

