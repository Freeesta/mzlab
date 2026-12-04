//! The kinetic columns of a `.mzfeat` (`kinetic-cols/1`, written by `table.kinetic_class@1` when `columns` is `on`): per row and condition the class code
//! and the numbers behind it. Row-major like `area` (index `row * conditions + condition`); an absent number is NaN, never 0. A table without the block is unchanged.

use mzlab_core::json::Value;
use mzlab_core::jsonb::{text, write, Obj};

/// Schema of the `"kinetic"` entry of the meta.
pub const KIN_SCHEMA: &str = "kinetic-cols/1";
/// The class of a code (`KinBlock::class`), in the order of the `kinetic-class/1` report.
pub const KIN_CLASSES: [&str; 4] = ["bell", "rising", "decreasing", "background"];

/// The class and numbers of every row in every condition; empty when the table has none.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KinBlock {
    pub conditions: Vec<String>,
    /// Index in `KIN_CLASSES`.
    pub class: Vec<u8>,
    pub max_t0: Vec<f64>,
    pub max_blank: Vec<f64>,
    pub treated_dark: Vec<f64>,
    pub t_max: Vec<f64>,
    pub t_half: Vec<f64>,
}

impl KinBlock {
    pub fn is_empty(&self) -> bool {
        self.conditions.is_empty()
    }

    /// The text of the `"kinetic"` entry of the meta.
    pub fn meta_json(&self) -> String {
        let names = self.conditions.iter().map(|c| text(c)).collect();
        let classes = KIN_CLASSES.iter().map(|c| text(c)).collect();
        write(
            &Obj::new()
                .put("schema", text(KIN_SCHEMA))
                .put("conditions", Value::Arr(names))
                .put("classes", Value::Arr(classes))
                .done(),
        )
    }

    /// The conditions of a meta written by `meta_json`; `None` when the table has no such entry or another schema.
    pub fn conditions_of(meta: &Value) -> Option<Vec<String>> {
        let k = meta.get("kinetic")?;
        if k.get("schema").and_then(Value::str) != Some(KIN_SCHEMA) {
            return None;
        }
        Some(
            k.get("conditions")?
                .arr()
                .iter()
                .filter_map(|c| c.str().map(str::to_string))
                .collect(),
        )
    }
}
