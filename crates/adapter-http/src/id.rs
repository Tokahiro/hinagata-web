use domain::{Invalid, Uuid};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The id of a person or an expense.
#[derive(Deserialize, Serialize, ToSchema)]
#[schema(format = "uuid")]
pub(crate) struct Id(String);

impl Id {
    pub(crate) fn parse(&self) -> Result<Uuid, Invalid> {
        self.0.parse()
    }
}

impl From<Uuid> for Id {
    fn from(id: Uuid) -> Self {
        Self(id.to_string())
    }
}
