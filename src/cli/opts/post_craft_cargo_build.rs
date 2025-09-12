use std::fmt::{Display, Formatter};

use clap::builder::PossibleValue;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Doc, Deserialize, Serialize, Ord, PartialOrd, Eq, PartialEq, Default)]
pub enum PostCraftCargoBuild {
    None,
    #[default]
    All,
    Check,
    Build,
    Test,
    Doc,
}
impl Display for PostCraftCargoBuild {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        let variant = self.variant_name_dash();
        write!(f, "{variant}")
    }
}
impl PostCraftCargoBuild {
    pub fn variant_name_pascal(&self) -> &'static str {
        match self {
            PostCraftCargoBuild::None => "None",
            PostCraftCargoBuild::All => "All",
            PostCraftCargoBuild::Check => "Check",
            PostCraftCargoBuild::Build => "Build",
            PostCraftCargoBuild::Test => "Test",
            PostCraftCargoBuild::Doc => "Doc",
        }
    }
    pub fn variant_name_dash(&self) -> &'static str {
        match self {
            PostCraftCargoBuild::None => "none",
            PostCraftCargoBuild::All => "all",
            PostCraftCargoBuild::Check => "cargo-check",
            PostCraftCargoBuild::Build => "cargo-build",
            PostCraftCargoBuild::Test => "cargo-test",
            PostCraftCargoBuild::Doc => "cargo-doc",
        }
    }

    pub fn variants<'a>() -> &'a [PostCraftCargoBuild] {
        &[
            PostCraftCargoBuild::None,
            PostCraftCargoBuild::All,
            PostCraftCargoBuild::Check,
            PostCraftCargoBuild::Test,
            PostCraftCargoBuild::Doc,
            PostCraftCargoBuild::Build,
        ]
    }
}
impl ValueEnum for PostCraftCargoBuild {
    fn value_variants<'a>() -> &'a [PostCraftCargoBuild] {
        PostCraftCargoBuild::variants()
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(
            PossibleValue::new(self.variant_name_dash())
                .alias(self.to_string().to_lowercase())
                .alias(self.to_string().to_uppercase())
                .alias(self.variant_name_pascal()),
        )
    }

    fn from_str(val: &str, ignore_case: bool) -> Result<PostCraftCargoBuild, String> {
        let val = if ignore_case {
            val.to_lowercase()
        } else {
            val.to_string()
        };
        let val = val.trim();
        for (vmethod, smet, dmet) in PostCraftCargoBuild::variants().iter().map(|m| {
            (
                m,
                if ignore_case {
                    m.variant_name_pascal().to_lowercase().to_string()
                } else {
                    m.variant_name_pascal().to_string()
                },
                if ignore_case {
                    m.variant_name_dash().to_lowercase().to_string()
                } else {
                    m.variant_name_dash().to_string()
                },
            )
        }) {
            if val == smet || val == dmet {
                return Ok(vmethod.clone());
            }
        }
        return Err(val.to_string());
    }
}
