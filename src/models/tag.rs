use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::Monitor;

/// A label shared across monitors, used to group and filter them.
#[model]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub color: TagColor,

    #[belongs_to_many]
    pub monitors: BelongsToMany<Monitor>,
}

impl Tag {
    /// Tags in the order people read them, whatever order they were loaded in.
    pub fn sorted(tags: &[Tag]) -> Vec<Tag> {
        let mut tags = tags.to_vec();
        tags.sort_by_key(|tag| tag.name.to_lowercase());

        tags
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TagColor {
    Slate,
    #[default]
    Blue,
    Cyan,
    Indigo,
    Pink,
    Orange,
}

impl TagColor {
    pub const ALL: [TagColor; 6] = [
        TagColor::Slate,
        TagColor::Blue,
        TagColor::Cyan,
        TagColor::Indigo,
        TagColor::Pink,
        TagColor::Orange,
    ];

    /// A stable pick for a tag created without a color, so the same name always gets the same one.
    pub fn for_name(name: &str) -> TagColor {
        let sum: usize = name.to_lowercase().bytes().map(usize::from).sum();

        Self::ALL[sum % Self::ALL.len()]
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Tag> {
        create!(Tag {
            name: laravel::str::random(12).to_lowercase(),
        })
    }
}
