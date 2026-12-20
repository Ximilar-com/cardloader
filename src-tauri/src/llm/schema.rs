//! The JSON an LLM service must answer in, within what both formats take (OpenAI's strict schemas, Claude's
//! structured outputs): every field required, nothing else allowed, no ranges or lengths. What a field means is its
//! description.

use serde::ser::{Serialize, SerializeMap, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum Schema {
    Text(String),
    Number(String),
    Flag(String),
    /// One of these words.
    Choice(String, Vec<String>),
    Object(Vec<(&'static str, Schema)>),
}

impl Schema {
    pub fn text(means: impl Into<String>) -> Schema {
        Schema::Text(means.into())
    }

    pub fn number(means: impl Into<String>) -> Schema {
        Schema::Number(means.into())
    }

    pub fn flag(means: impl Into<String>) -> Schema {
        Schema::Flag(means.into())
    }

    pub fn choice<S: Into<String>>(
        means: impl Into<String>,
        of: impl IntoIterator<Item = S>,
    ) -> Schema {
        Schema::Choice(means.into(), of.into_iter().map(Into::into).collect())
    }
}

/// The fields of an object in their own order: a model answers them in the order it is given them, so what it sees
/// comes before what it makes of it. A `serde_json::Value` would sort them.
struct Fields<'a>(&'a [(&'static str, Schema)]);

impl Serialize for Fields<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.0.iter().map(|(name, schema)| (name, schema)))
    }
}

impl Serialize for Schema {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(None)?;
        let mut kind = |kind: &str, means: &str| {
            map.serialize_entry("type", kind)?;
            if !means.is_empty() {
                map.serialize_entry("description", means)?;
            }
            Ok(())
        };
        match self {
            Schema::Text(means) => kind("string", means)?,
            Schema::Number(means) => kind("number", means)?,
            Schema::Flag(means) => kind("boolean", means)?,
            Schema::Choice(means, of) => {
                kind("string", means)?;
                map.serialize_entry("enum", of)?;
            }
            Schema::Object(fields) => {
                kind("object", "")?;
                map.serialize_entry("properties", &Fields(fields))?;
                let names: Vec<&str> = fields.iter().map(|(name, _)| *name).collect();
                map.serialize_entry("required", &names)?;
                map.serialize_entry("additionalProperties", &false)?;
            }
        }
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn writes_strict_schemas_with_the_fields_in_order() {
        let schema = Schema::Object(vec![
            ("note", Schema::text("what you see")),
            ("grade", Schema::number("")),
            (
                "back",
                Schema::Object(vec![("a", Schema::flag("")), ("B", Schema::text(""))]),
            ),
            ("certainty", Schema::choice("", ["high", "low"])),
        ]);
        let text = serde_json::to_string(&schema).unwrap();
        // In the order given, not the alphabet's.
        assert!(text.find("note").unwrap() < text.find("grade").unwrap());
        assert!(text.find("\"grade\"").unwrap() < text.find("\"back\"").unwrap());
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            value,
            json!({
                "type": "object",
                "properties": {
                    "note": {"type": "string", "description": "what you see"},
                    "grade": {"type": "number"},
                    "back": {
                        "type": "object",
                        "properties": {"a": {"type": "boolean"}, "B": {"type": "string"}},
                        "required": ["a", "B"],
                        "additionalProperties": false,
                    },
                    "certainty": {"type": "string", "enum": ["high", "low"]},
                },
                "required": ["note", "grade", "back", "certainty"],
                "additionalProperties": false,
            })
        );
    }
}
