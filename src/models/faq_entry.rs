use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// A question and its answer, which the Discord server maintains and the bot uploads
#[model]
pub struct FaqEntry {
    #[key]
    pub identifier: i32,
    pub topic: String,
    pub source_text: String,
    pub converted_html: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl FaqEntry {
    pub fn for_display(&self) -> serde_json::Value {
        serde_json::json!({ "identifier": self.identifier, "topic": self.topic, "body": self.converted_html })
    }
}

#[factory(FaqEntry)]
pub struct FaqEntryFactory;

impl FaqEntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<FaqEntry> {
        create!(FaqEntry {
            identifier: fake.unique().number(0..9999),
            topic: fake.sentence(),
            source_text: fake.sentence(),
            converted_html: format!("<p>{}</p>", fake.sentence()),
        })
    }
}
