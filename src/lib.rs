//! TODO: follow-up on automatically harvesting structs/enums from
//! dependency crates that implement std::error::Error then add them
//! to the errors.rs.tera template as ThisError #[from] ...
pub mod helpers;
pub use crate::helpers::{
    absolute_path,
    acceptable_crate_name,
    capitalize_string,
    crate_name_from_path,
    extend_table,
    into_acceptable_crate_name,
    into_acceptable_error_type_name,
    into_acceptable_name,
    into_acceptable_package_name,
    package_name_from_string_or_path,
    path_to_entry_path,
    slug,
    strip_ends,
    struct_name_from_package_name,
    to_pascal_case,
    valid_crate_name,
    valid_manifest_path,
    valid_package_name,
    valid_subcommand_name,
    words,
};
pub mod templates;
pub use templates::{render, render_cli, render_info_string, tera, tera_info};

#[doc(hidden)] pub(crate) mod dependencies;
#[doc(inline)] pub use dependencies::Dependency;

pub mod cli;
pub use cli::{ClapExecuter, Craft, history_entry_from_runtime, write_history};

pub mod errors;
pub use errors::{Error, ExecutionResult, Result};
