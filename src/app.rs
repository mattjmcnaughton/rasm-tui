use crate::secrets::{SecretDetail, SecretsError, SecretsRepository};
use crate::tree::Tree;

/// Application mode/state
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    /// Browsing the secrets tree
    Browse,
    /// Viewing a secret's details
    View,
    /// Creating a new secret
    Create,
    /// Editing an existing secret
    Edit,
    /// Confirming deletion
    DeleteConfirm,
}

/// Input field being edited
#[derive(Debug, Clone, PartialEq)]
pub enum InputField {
    Name,
    Value,
}

/// Application state
pub struct App<R: SecretsRepository> {
    pub repo: R,
    pub mode: Mode,
    pub tree: Tree,
    pub selected_secret: Option<SecretDetail>,
    pub value_visible: bool,
    pub input_name: String,
    pub input_value: String,
    pub input_field: InputField,
    pub error: Option<String>,
    pub loading: bool,
    /// Parsed JSON fields for navigation (key, value pairs)
    /// Only populated when viewing a JSON secret that is an object
    pub json_fields: Vec<(String, String)>,
    /// Currently selected JSON field index (0-based)
    pub json_field_cursor: usize,
    /// Whether the current secret is a navigable JSON object
    pub is_json_secret: bool,
}

impl<R: SecretsRepository> App<R> {
    pub fn new(repo: R) -> Self {
        Self {
            repo,
            mode: Mode::Browse,
            tree: Tree::from_secrets(&[]),
            selected_secret: None,
            value_visible: false,
            input_name: String::new(),
            input_value: String::new(),
            input_field: InputField::Name,
            error: None,
            loading: false,
            json_fields: Vec::new(),
            json_field_cursor: 0,
            is_json_secret: false,
        }
    }

    /// Load secrets from repository and build tree
    pub async fn load_secrets(&mut self) -> Result<(), SecretsError> {
        self.loading = true;
        self.error = None;

        match self.repo.list().await {
            Ok(secrets) => {
                self.tree = Tree::from_secrets(&secrets);
                self.loading = false;
                Ok(())
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.loading = false;
                Err(e)
            }
        }
    }

    /// Navigate down in tree (j)
    pub fn move_down(&mut self) {
        if self.mode == Mode::Browse {
            self.tree.move_down();
        }
    }

    /// Navigate up in tree (k)
    pub fn move_up(&mut self) {
        if self.mode == Mode::Browse {
            self.tree.move_up();
        }
    }

    /// Go to top of tree (gg)
    pub fn go_to_top(&mut self) {
        if self.mode == Mode::Browse {
            self.tree.go_to_top();
        }
    }

    /// Go to bottom of tree (G)
    pub fn go_to_bottom(&mut self) {
        if self.mode == Mode::Browse {
            self.tree.go_to_bottom();
        }
    }

    /// Expand directory or view secret (l / Enter)
    pub async fn select(&mut self) {
        if self.mode != Mode::Browse {
            return;
        }

        if self.tree.is_directory_selected() {
            self.tree.expand();
        } else if let Some(name) = self.tree.selected_secret_name() {
            self.view_secret(&name).await;
        }
    }

    /// Collapse directory or go back (h)
    pub fn collapse_or_back(&mut self) {
        match self.mode {
            Mode::Browse => {
                if self.tree.is_directory_selected() {
                    self.tree.collapse();
                }
            }
            Mode::View => {
                self.back_to_browse();
            }
            _ => {}
        }
    }

    /// View a specific secret
    async fn view_secret(&mut self, name: &str) {
        self.loading = true;
        self.error = None;

        match self.repo.get(name).await {
            Ok(detail) => {
                // Parse JSON fields for navigation
                self.json_fields = Self::parse_json_fields(&detail.value);
                self.is_json_secret = !self.json_fields.is_empty();
                self.json_field_cursor = 0;

                self.selected_secret = Some(detail);
                self.value_visible = false;
                self.mode = Mode::View;
                self.loading = false;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.loading = false;
            }
        }
    }

    /// Parse top-level JSON fields from a value string.
    /// Returns empty vec if not valid JSON or if JSON is not an object.
    fn parse_json_fields(value: &str) -> Vec<(String, String)> {
        use serde_json::Value;

        let Ok(parsed) = serde_json::from_str::<Value>(value) else {
            return Vec::new();
        };

        let Value::Object(map) = parsed else {
            return Vec::new();
        };

        map.into_iter()
            .map(|(key, val)| {
                // Convert value to display string
                let display = match &val {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                (key, display)
            })
            .collect()
    }

    /// Toggle secret value visibility (Space)
    pub fn toggle_value_visibility(&mut self) {
        if self.mode == Mode::View {
            self.value_visible = !self.value_visible;
        }
    }

    /// Move JSON field cursor down (j / Down arrow)
    pub fn json_field_down(&mut self) {
        if self.mode == Mode::View && self.is_json_secret && !self.json_fields.is_empty() {
            if self.json_field_cursor < self.json_fields.len() - 1 {
                self.json_field_cursor += 1;
            }
        }
    }

    /// Move JSON field cursor up (k / Up arrow)
    pub fn json_field_up(&mut self) {
        if self.mode == Mode::View && self.is_json_secret {
            if self.json_field_cursor > 0 {
                self.json_field_cursor -= 1;
            }
        }
    }

    /// Get the currently selected JSON field value (for copying)
    pub fn selected_json_value(&self) -> Option<&str> {
        if self.is_json_secret {
            self.json_fields
                .get(self.json_field_cursor)
                .map(|(_, v)| v.as_str())
        } else {
            // For non-JSON secrets, return the whole value
            self.selected_secret.as_ref().map(|s| s.value.as_str())
        }
    }

    /// Return to browse mode (Esc / q from view)
    pub fn back_to_browse(&mut self) {
        self.mode = Mode::Browse;
        self.selected_secret = None;
        self.value_visible = false;
        self.json_fields.clear();
        self.json_field_cursor = 0;
        self.is_json_secret = false;
        self.clear_input();
    }

    /// Start creating a new secret (o)
    pub fn start_create(&mut self) {
        if self.mode == Mode::Browse {
            self.clear_input();
            self.mode = Mode::Create;
            self.input_field = InputField::Name;
        }
    }

    /// Start editing the current secret (e / i)
    pub fn start_edit(&mut self) {
        if self.mode == Mode::View {
            if let Some(secret) = &self.selected_secret {
                self.input_value = secret.value.clone();
                self.mode = Mode::Edit;
                self.input_field = InputField::Value;
            }
        }
    }

    /// Confirm creation of a new secret
    pub async fn confirm_create(&mut self) {
        if self.mode != Mode::Create {
            return;
        }

        let name = self.input_name.trim();
        let value = self.input_value.clone();

        if name.is_empty() {
            self.error = Some("Secret name cannot be empty".to_string());
            return;
        }

        self.loading = true;
        self.error = None;

        match self.repo.create(name, &value).await {
            Ok(_) => {
                self.clear_input();
                self.mode = Mode::Browse;
                // Reload the tree to show the new secret
                let _ = self.load_secrets().await;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.loading = false;
            }
        }
    }

    /// Confirm edit of current secret
    pub async fn confirm_edit(&mut self) {
        if self.mode != Mode::Edit {
            return;
        }

        let Some(secret) = &self.selected_secret else {
            return;
        };

        let name = secret.name.clone();
        let value = self.input_value.clone();

        self.loading = true;
        self.error = None;

        match self.repo.update(&name, &value).await {
            Ok(updated) => {
                self.selected_secret = Some(updated);
                self.mode = Mode::View;
                self.loading = false;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.loading = false;
            }
        }
    }

    /// Start delete confirmation (d)
    pub fn start_delete(&mut self) {
        if self.mode == Mode::Browse && self.tree.selected_secret_name().is_some() {
            self.mode = Mode::DeleteConfirm;
        }
    }

    /// Confirm deletion (y)
    pub async fn confirm_delete(&mut self) {
        if self.mode != Mode::DeleteConfirm {
            return;
        }

        let Some(name) = self.tree.selected_secret_name() else {
            self.mode = Mode::Browse;
            return;
        };

        self.loading = true;
        self.error = None;

        match self.repo.delete(&name).await {
            Ok(()) => {
                self.mode = Mode::Browse;
                let _ = self.load_secrets().await;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.mode = Mode::Browse;
                self.loading = false;
            }
        }
    }

    /// Cancel current operation (Esc)
    pub fn cancel(&mut self) {
        match self.mode {
            Mode::Create | Mode::DeleteConfirm => {
                self.clear_input();
                self.mode = Mode::Browse;
            }
            Mode::Edit => {
                self.clear_input();
                self.mode = Mode::View;
            }
            Mode::View => {
                self.back_to_browse();
            }
            Mode::Browse => {}
        }
    }

    /// Handle character input
    pub fn handle_char(&mut self, c: char) {
        match self.mode {
            Mode::Create => match self.input_field {
                InputField::Name => self.input_name.push(c),
                InputField::Value => self.input_value.push(c),
            },
            Mode::Edit => {
                self.input_value.push(c);
            }
            _ => {}
        }
    }

    /// Handle backspace
    pub fn handle_backspace(&mut self) {
        match self.mode {
            Mode::Create => match self.input_field {
                InputField::Name => {
                    self.input_name.pop();
                }
                InputField::Value => {
                    self.input_value.pop();
                }
            },
            Mode::Edit => {
                self.input_value.pop();
            }
            _ => {}
        }
    }

    /// Switch to next input field (Tab)
    pub fn next_field(&mut self) {
        if self.mode == Mode::Create {
            self.input_field = match self.input_field {
                InputField::Name => InputField::Value,
                InputField::Value => InputField::Name,
            };
        }
    }

    fn clear_input(&mut self) {
        self.input_name.clear();
        self.input_value.clear();
        self.input_field = InputField::Name;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::FakeSecretsRepository;

    fn app_with_secrets(secrets: Vec<(&str, &str)>) -> App<FakeSecretsRepository> {
        App::new(FakeSecretsRepository::with_secrets(secrets))
    }

    #[tokio::test]
    async fn test_load_secrets() {
        let mut app = app_with_secrets(vec![("prod/db/pass", "secret"), ("staging/key", "value")]);
        app.load_secrets().await.unwrap();

        assert!(!app.tree.is_empty());
        assert_eq!(app.tree.visible_count(), 2); // Two root directories
    }

    #[tokio::test]
    async fn test_navigation() {
        let mut app = app_with_secrets(vec![("a", "1"), ("b", "2"), ("c", "3")]);
        app.load_secrets().await.unwrap();

        assert_eq!(app.tree.cursor, 0);

        app.move_down();
        assert_eq!(app.tree.cursor, 1);

        app.move_up();
        assert_eq!(app.tree.cursor, 0);

        app.go_to_bottom();
        assert_eq!(app.tree.cursor, 2);

        app.go_to_top();
        assert_eq!(app.tree.cursor, 0);
    }

    #[tokio::test]
    async fn test_view_secret() {
        let mut app = app_with_secrets(vec![("my-secret", "my-value")]);
        app.load_secrets().await.unwrap();

        // Select the secret
        app.select().await;

        assert_eq!(app.mode, Mode::View);
        assert!(app.selected_secret.is_some());
        assert_eq!(app.selected_secret.as_ref().unwrap().value, "my-value");
        assert!(!app.value_visible);
    }

    #[tokio::test]
    async fn test_toggle_value_visibility() {
        let mut app = app_with_secrets(vec![("secret", "value")]);
        app.load_secrets().await.unwrap();
        app.select().await;

        assert!(!app.value_visible);

        app.toggle_value_visibility();
        assert!(app.value_visible);

        app.toggle_value_visibility();
        assert!(!app.value_visible);
    }

    #[tokio::test]
    async fn test_back_to_browse() {
        let mut app = app_with_secrets(vec![("secret", "value")]);
        app.load_secrets().await.unwrap();
        app.select().await;

        assert_eq!(app.mode, Mode::View);

        app.back_to_browse();
        assert_eq!(app.mode, Mode::Browse);
        assert!(app.selected_secret.is_none());
    }

    #[tokio::test]
    async fn test_create_secret() {
        let mut app = app_with_secrets(vec![]);
        app.load_secrets().await.unwrap();

        app.start_create();
        assert_eq!(app.mode, Mode::Create);

        // Type name
        for c in "new-secret".chars() {
            app.handle_char(c);
        }
        assert_eq!(app.input_name, "new-secret");

        // Switch to value field
        app.next_field();
        assert_eq!(app.input_field, InputField::Value);

        // Type value
        for c in "new-value".chars() {
            app.handle_char(c);
        }
        assert_eq!(app.input_value, "new-value");

        // Confirm
        app.confirm_create().await;
        assert_eq!(app.mode, Mode::Browse);

        // Verify secret exists
        let secret = app.repo.get("new-secret").await.unwrap();
        assert_eq!(secret.value, "new-value");
    }

    #[tokio::test]
    async fn test_edit_secret() {
        let mut app = app_with_secrets(vec![("secret", "old-value")]);
        app.load_secrets().await.unwrap();

        // View the secret
        app.select().await;
        assert_eq!(app.mode, Mode::View);

        // Start editing
        app.start_edit();
        assert_eq!(app.mode, Mode::Edit);
        assert_eq!(app.input_value, "old-value");

        // Clear and type new value
        app.input_value.clear();
        for c in "new-value".chars() {
            app.handle_char(c);
        }

        // Confirm
        app.confirm_edit().await;
        assert_eq!(app.mode, Mode::View);
        assert_eq!(app.selected_secret.as_ref().unwrap().value, "new-value");
    }

    #[tokio::test]
    async fn test_delete_secret() {
        let mut app = app_with_secrets(vec![("to-delete", "value")]);
        app.load_secrets().await.unwrap();

        // Start delete
        app.start_delete();
        assert_eq!(app.mode, Mode::DeleteConfirm);

        // Confirm
        app.confirm_delete().await;
        assert_eq!(app.mode, Mode::Browse);

        // Verify deleted
        let result = app.repo.get("to-delete").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_cancel_operations() {
        let mut app = app_with_secrets(vec![("secret", "value")]);
        app.load_secrets().await.unwrap();

        // Cancel create
        app.start_create();
        app.handle_char('a');
        app.cancel();
        assert_eq!(app.mode, Mode::Browse);
        assert!(app.input_name.is_empty());

        // Cancel delete
        app.start_delete();
        app.cancel();
        assert_eq!(app.mode, Mode::Browse);

        // Cancel view
        app.select().await;
        app.cancel();
        assert_eq!(app.mode, Mode::Browse);

        // Cancel edit
        app.select().await;
        app.start_edit();
        app.cancel();
        assert_eq!(app.mode, Mode::View);
    }

    #[tokio::test]
    async fn test_backspace() {
        let mut app = app_with_secrets(vec![]);

        app.start_create();
        for c in "test".chars() {
            app.handle_char(c);
        }
        assert_eq!(app.input_name, "test");

        app.handle_backspace();
        assert_eq!(app.input_name, "tes");

        app.handle_backspace();
        app.handle_backspace();
        app.handle_backspace();
        assert_eq!(app.input_name, "");

        // Extra backspace should not panic
        app.handle_backspace();
        assert_eq!(app.input_name, "");
    }

    #[tokio::test]
    async fn test_expand_collapse_directory() {
        let mut app = app_with_secrets(vec![("prod/db/pass", "secret")]);
        app.load_secrets().await.unwrap();

        // Initially collapsed
        assert_eq!(app.tree.visible_count(), 1);

        // Expand via select
        app.select().await;
        assert_eq!(app.tree.visible_count(), 2); // prod -> db

        // Collapse via collapse_or_back
        app.collapse_or_back();
        assert_eq!(app.tree.visible_count(), 1);
    }

    #[tokio::test]
    async fn test_json_secret_parsing() {
        let mut app = app_with_secrets(vec![(
            "json-secret",
            r#"{"username":"admin","password":"secret123"}"#,
        )]);
        app.load_secrets().await.unwrap();
        app.select().await;

        assert!(app.is_json_secret);
        assert_eq!(app.json_fields.len(), 2);
        assert_eq!(app.json_field_cursor, 0);
    }

    #[tokio::test]
    async fn test_non_json_secret() {
        let mut app = app_with_secrets(vec![("plain-secret", "just a plain value")]);
        app.load_secrets().await.unwrap();
        app.select().await;

        assert!(!app.is_json_secret);
        assert!(app.json_fields.is_empty());
    }

    #[tokio::test]
    async fn test_json_array_not_navigable() {
        // JSON arrays are valid JSON but not navigable objects
        let mut app = app_with_secrets(vec![("array-secret", r#"[1, 2, 3]"#)]);
        app.load_secrets().await.unwrap();
        app.select().await;

        assert!(!app.is_json_secret);
        assert!(app.json_fields.is_empty());
    }

    #[tokio::test]
    async fn test_json_field_navigation() {
        let mut app = app_with_secrets(vec![(
            "json-secret",
            r#"{"a":"1","b":"2","c":"3"}"#,
        )]);
        app.load_secrets().await.unwrap();
        app.select().await;
        app.toggle_value_visibility(); // Must be visible to navigate

        assert_eq!(app.json_field_cursor, 0);

        app.json_field_down();
        assert_eq!(app.json_field_cursor, 1);

        app.json_field_down();
        assert_eq!(app.json_field_cursor, 2);

        app.json_field_down(); // Should stay at 2 (last item)
        assert_eq!(app.json_field_cursor, 2);

        app.json_field_up();
        assert_eq!(app.json_field_cursor, 1);

        app.json_field_up();
        assert_eq!(app.json_field_cursor, 0);

        app.json_field_up(); // Should stay at 0
        assert_eq!(app.json_field_cursor, 0);
    }

    #[tokio::test]
    async fn test_selected_json_value() {
        let mut app = app_with_secrets(vec![(
            "json-secret",
            r#"{"username":"admin","password":"secret123"}"#,
        )]);
        app.load_secrets().await.unwrap();
        app.select().await;

        // Should return some value
        let value = app.selected_json_value();
        assert!(value.is_some());
    }

    #[tokio::test]
    async fn test_selected_value_for_non_json() {
        let mut app = app_with_secrets(vec![("plain-secret", "my-plain-value")]);
        app.load_secrets().await.unwrap();
        app.select().await;

        // For non-JSON secrets, returns the whole value
        let value = app.selected_json_value();
        assert_eq!(value, Some("my-plain-value"));
    }

    #[tokio::test]
    async fn test_json_state_cleared_on_back() {
        let mut app = app_with_secrets(vec![(
            "json-secret",
            r#"{"key":"value"}"#,
        )]);
        app.load_secrets().await.unwrap();
        app.select().await;

        assert!(app.is_json_secret);
        assert!(!app.json_fields.is_empty());

        app.back_to_browse();

        assert!(!app.is_json_secret);
        assert!(app.json_fields.is_empty());
        assert_eq!(app.json_field_cursor, 0);
    }
}
