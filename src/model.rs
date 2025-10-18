#[derive(Debug, Clone)]
pub struct LogEvent {
    pub timestamp: String,
    pub level: String,
    pub logger: String,
    pub message: String,
    pub root_cause: Option<String>,
    pub stacktrace: Vec<String>,
}

impl LogEvent {
    pub fn new(
        timestamp: String,
        level: String,
        logger: String,
        message: String,
    ) -> Self {
        Self {
            timestamp,
            level,
            logger,
            message,
            root_cause: None,
            stacktrace: Vec::new(),
        }
    }

    pub fn add_stacktrace_line(&mut self, line: String) {
        self.stacktrace.push(line);
    }

    pub fn set_root_cause(&mut self, cause: String) {
        self.root_cause = Some(cause);
    }

    pub fn signature(&self) -> String {
        format!("{}:{}", self.logger, self.message)
    }
}
