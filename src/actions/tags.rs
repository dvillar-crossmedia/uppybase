use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::models::{Tag, TagColor};

/// A tag as a person or API client names it. A name nobody used before creates the tag.
#[laravel::input]
#[derive(Clone)]
pub struct TagChoice {
    #[validate(required, max_length(32))]
    pub name: String,
    pub color: Option<TagColor>,
}

/// The ids of the chosen tags, matched by name regardless of case. A chosen color recolors the tag everywhere.
pub async fn resolve(choices: Vec<TagChoice>) -> laravel::Result<Vec<Uuid>> {
    let mut known = Tag::all().await?;
    let mut ids = Vec::new();

    for choice in choices {
        let name = choice.name.trim();
        let existing = known.iter_mut().find(|tag| is_same_name(&tag.name, name));

        let id = match existing {
            Some(tag) => {
                if let Some(color) = choice.color.filter(|color| *color != tag.color) {
                    update!(tag { color }).await?;
                }

                tag.id
            }
            None if name.is_empty() => continue,
            None => {
                let tag = create!(Tag {
                    name,
                    color: choice.color.unwrap_or_else(|| TagColor::for_name(name)),
                })
                .await?;
                let id = tag.id;
                known.push(tag);

                id
            }
        };

        if !ids.contains(&id) {
            ids.push(id);
        }
    }

    Ok(ids)
}

/// The tag that already goes by this name, if any. Names are unique regardless of case.
pub async fn named(name: &str) -> laravel::Result<Option<Tag>> {
    let tags = Tag::all().await?;

    Ok(tags.into_iter().find(|tag| is_same_name(&tag.name, name)))
}

fn is_same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}
