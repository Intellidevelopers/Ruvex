use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct Query {
    pub title: String,
}

#[derive(Serialize)]
pub(super) struct Preview {
    title: String,
    slug: String,
}

impl Query {
    pub fn preview(self) -> Option<Preview> {
        let title = self.title.trim();
        if title.chars().count() > 120 {
            return None;
        }
        Some(Preview {
            slug: crate::slug::from_title(title)?,
            title: title.to_owned(),
        })
    }
}
