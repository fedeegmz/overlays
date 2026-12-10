use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayField {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: String,
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept: Option<Vec<String>>,
    /// Editable from the remote control. Only effective when the template is
    /// remote too, and never for `file` fields.
    #[serde(default)]
    pub remote: bool,
}

impl OverlayField {
    /// Marked remote and not a `file` field. The template must also be
    /// remote for the field to reach the phone.
    pub fn is_remote_editable(&self) -> bool {
        self.remote && self.field_type != "file"
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    /// Folder relative to the overlays dir, `/`-separated; empty for the root.
    pub folder: String,
    pub fields: Vec<OverlayField>,
    /// Available on the remote control (listed, show, hide, presets).
    pub remote: bool,
}

impl TemplateInfo {
    /// What the remote control may see of this template: `None` when it is
    /// not remote, otherwise the template with only its remote-editable fields.
    pub fn remote_view(&self) -> Option<TemplateInfo> {
        if !self.remote {
            return None;
        }
        Some(TemplateInfo {
            fields: self
                .fields
                .iter()
                .filter(|f| f.is_remote_editable())
                .cloned()
                .collect(),
            ..self.clone()
        })
    }

    /// Keys a remote client may write: none unless the template is remote.
    pub fn remote_editable_keys(&self) -> impl Iterator<Item = &str> {
        self.fields
            .iter()
            .filter(|f| self.remote && f.is_remote_editable())
            .map(|f| f.key.as_str())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Manifest {
    pub templates: Vec<TemplateInfo>,
    /// Every folder (including empty ones) relative to the overlays dir.
    pub folders: Vec<String>,
}

impl Manifest {
    pub fn find(&self, id: &str) -> Option<&TemplateInfo> {
        self.templates.iter().find(|t| t.id == id)
    }

    /// True when `id` is in the catalog and marked remote.
    pub fn is_remote(&self, id: &str) -> bool {
        self.find(id).is_some_and(|t| t.remote)
    }

    /// The catalog as the remote control sees it: remote templates with
    /// their remote-editable fields, and only the folders that hold one of
    /// them (at any depth), so names of hidden overlays never leak.
    pub fn remote_view(&self) -> Manifest {
        let templates: Vec<TemplateInfo> = self
            .templates
            .iter()
            .filter_map(TemplateInfo::remote_view)
            .collect();
        let folders = self
            .folders
            .iter()
            .filter(|folder| {
                templates.iter().any(|t| {
                    t.folder == **folder
                        || t.folder
                            .strip_prefix(folder.as_str())
                            .is_some_and(|rest| rest.starts_with('/'))
                })
            })
            .cloned()
            .collect();
        Manifest { templates, folders }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(key: &str, field_type: &str, remote: bool) -> OverlayField {
        OverlayField {
            key: key.into(),
            label: key.into(),
            field_type: field_type.into(),
            default: None,
            min: None,
            max: None,
            step: None,
            accept: None,
            remote,
        }
    }

    fn template(id: &str, folder: &str, remote: bool, fields: Vec<OverlayField>) -> TemplateInfo {
        TemplateInfo {
            id: id.into(),
            name: id.into(),
            path: format!("{id}/index.html"),
            folder: folder.into(),
            fields,
            remote,
        }
    }

    #[test]
    fn field_remote_defaults_to_false() {
        let f: OverlayField =
            serde_json::from_str(r#"{ "key": "a", "label": "A", "type": "text" }"#).unwrap();
        assert!(!f.remote);
        let f: OverlayField =
            serde_json::from_str(r#"{ "key": "a", "label": "A", "type": "text", "remote": true }"#)
                .unwrap();
        assert!(f.remote);
    }

    #[test]
    fn remote_flags_are_serialized() {
        let t = template("t", "", true, vec![field("a", "text", false)]);
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(json["remote"], true);
        assert_eq!(json["fields"][0]["remote"], false);
    }

    #[test]
    fn file_fields_are_never_remote_editable() {
        assert!(field("a", "text", true).is_remote_editable());
        assert!(!field("a", "text", false).is_remote_editable());
        assert!(!field("f", "file", true).is_remote_editable());
    }

    #[test]
    fn template_remote_view_keeps_only_remote_editable_fields() {
        let t = template(
            "t",
            "",
            true,
            vec![
                field("a", "text", true),
                field("b", "color", false),
                field("f", "file", true),
            ],
        );
        let view = t.remote_view().unwrap();
        let keys: Vec<_> = view.fields.iter().map(|f| f.key.as_str()).collect();
        assert_eq!(keys, ["a"]);
        assert_eq!(t.remote_editable_keys().collect::<Vec<_>>(), ["a"]);
    }

    #[test]
    fn non_remote_template_has_no_view_and_no_editable_keys() {
        let t = template("t", "", false, vec![field("a", "text", true)]);
        assert!(t.remote_view().is_none());
        assert_eq!(t.remote_editable_keys().count(), 0);
    }

    #[test]
    fn remote_template_without_remote_fields_is_listed() {
        let t = template("t", "", true, vec![field("a", "text", false)]);
        assert!(t.remote_view().unwrap().fields.is_empty());
    }

    #[test]
    fn manifest_remote_view_filters_templates_and_folders() {
        let manifest = Manifest {
            templates: vec![
                template("shown", "streams/intro", true, vec![]),
                template("hidden", "secret", false, vec![]),
                template("root", "", true, vec![]),
            ],
            folders: vec![
                "empty".into(),
                "secret".into(),
                "streams".into(),
                "streams/intro".into(),
                "streams-old".into(),
            ],
        };
        let view = manifest.remote_view();
        let ids: Vec<_> = view.templates.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["shown", "root"]);
        assert_eq!(view.folders, ["streams", "streams/intro"]);
        assert!(manifest.is_remote("shown"));
        assert!(!manifest.is_remote("hidden"));
        assert!(!manifest.is_remote("missing"));
    }
}
