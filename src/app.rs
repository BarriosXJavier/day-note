use std::{
    fs,
    path::{Path, PathBuf},
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::tasks::{self, Task};

pub enum ViewMode {
    Browser,
    TaskView,
}

pub struct App {
    pub running: bool,
    pub mode: ViewMode,
    // browser
    pub vault_root: PathBuf,
    pub cwd: PathBuf,
    pub entries: Vec<PathBuf>,
    pub selected: usize,
    // task view
    pub current_file: Option<PathBuf>,
    pub tasks: Vec<Task>,
    pub task_selected: usize,
}

impl App {
    pub fn new(vault_root: PathBuf) -> anyhow::Result<Self> {
        let mut app = Self {
            running: true,
            mode: ViewMode::Browser,
            cwd: vault_root.clone(),
            vault_root,
            entries: vec![],
            selected: 0,
            current_file: None,
            tasks: vec![],
            task_selected: 0,
        };
        app.refresh_entries()?;
        Ok(app)
    }

    pub fn handle_events(&mut self) -> anyhow::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                self.handle_key(key.code)?;
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, code: KeyCode) -> anyhow::Result<()> {
        match self.mode {
            ViewMode::Browser => self.handle_browser_key(code)?,
            ViewMode::TaskView => self.handle_taskview_key(code)?,
        }
        Ok(())
    }

    fn handle_browser_key(&mut self, code: KeyCode) -> anyhow::Result<()> {
        match code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Char('j') | KeyCode::Down => self.select_next(),
            KeyCode::Char('k') | KeyCode::Up => self.select_prev(),
            KeyCode::Char('l') | KeyCode::Enter => self.enter_selection()?,
            KeyCode::Char('h') | KeyCode::Esc => self.go_up()?,
            _ => {}
        }
        Ok(())
    }

    fn handle_taskview_key(&mut self, code: KeyCode) -> anyhow::Result<()> {
        match code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Char('h') | KeyCode::Esc => self.mode = ViewMode::Browser,
            KeyCode::Char('j') | KeyCode::Down => self.select_task_next(),
            KeyCode::Char('k') | KeyCode::Up => self.select_task_prev(),
            KeyCode::Char(' ') => self.toggle_selected_task()?,
            _ => {}
        }
        Ok(())
    }

    fn select_next(&mut self) {
        if !self.entries.is_empty() {
            self.selected = (self.selected + 1).min(self.entries.len() - 1);
        }
    }

    fn select_prev(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    fn select_task_next(&mut self) {
        if !self.tasks.is_empty() {
            self.task_selected = (self.task_selected + 1).min(self.tasks.len() - 1);
        }
    }

    fn select_task_prev(&mut self) {
        self.task_selected = self.task_selected.saturating_sub(1);
    }

    fn toggle_selected_task(&mut self) -> anyhow::Result<()> {
        let Some(path) = self.current_file.clone() else {
            return Ok(());
        };
        let Some(task) = self.tasks.get(self.task_selected) else {
            return Ok(());
        };
        tasks::toggle(&path, task)?;
        // re-parse so in-memory state matches the file
        self.tasks = tasks::parse(&path)?;
        Ok(())
    }

    fn enter_selection(&mut self) -> anyhow::Result<()> {
        let Some(path) = self.entries.get(self.selected).cloned() else {
            return Ok(());
        };
        if path.is_dir() {
            self.cwd = path;
            self.refresh_entries()?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            self.open_file(path)?;
        }
        Ok(())
    }

    fn open_file(&mut self, path: PathBuf) -> anyhow::Result<()> {
        self.tasks = tasks::parse(&path)?;
        self.task_selected = 0;
        self.current_file = Some(path);
        self.mode = ViewMode::TaskView;
        Ok(())
    }

    fn go_up(&mut self) -> anyhow::Result<()> {
        if self.cwd != self.vault_root {
            if let Some(parent) = self.cwd.parent().map(Path::to_path_buf) {
                self.cwd = parent;
                self.refresh_entries()?;
            }
        }
        Ok(())
    }

    fn refresh_entries(&mut self) -> anyhow::Result<()> {
        self.entries = read_dir_sorted(&self.cwd)?;
        self.selected = 0;
        Ok(())
    }
}

fn read_dir_sorted(path: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut entries: Vec<PathBuf> = fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| !n.starts_with('.'))
                .unwrap_or(false)
        })
        .collect();

    entries.sort_by(|a, b| b.is_dir().cmp(&a.is_dir()).then(a.cmp(b)));

    Ok(entries)
}
