use app::models::{CrowdinUser, TranslationProgress, Translator};
use app::support::crowdin;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn credits_list_the_translators_of_the_language(_app: Application) {
    create!(CrowdinUser {
        id: 7,
        username: "ada",
        full_name: "Ada L",
        avatar_url: None::<&str>,
        user_id: None::<laravel::str::Uuid>
    })
    .await
    .unwrap();
    create!(CrowdinUser {
        id: 8,
        username: "REMOVED_USER",
        full_name: None::<&str>,
        avatar_url: None::<&str>,
        user_id: None::<laravel::str::Uuid>
    })
    .await
    .unwrap();

    for user in [7, 8] {
        create!(Translator {
            project_id: 0,
            crowdin_user_id: user,
            language_code: "de",
            translated: 3,
            approved: 0,
            voted: 0
        })
        .await
        .unwrap();
    }
    create!(TranslationProgress {
        project_id: 0,
        language_code: "de",
        translation: 80,
        approval: 40
    })
    .await
    .unwrap();

    let data = crowdin::locale_data("de").await.unwrap();

    assert_eq!(data["credits"].as_array().unwrap().len(), 1);
    assert_eq!(data["credits"][0]["displayName"], "Ada L");
    assert_eq!(data["credits"][0]["url"], "https://crowdin.com/profile/ada");
    assert_eq!(
        data["progress"],
        serde_json::json!({ "translation": 80, "approval": 40 })
    );
}

#[laravel::test]
async fn regions_the_url_leaves_out_map_to_crowdins_codes(_app: Application) {
    create!(CrowdinUser {
        id: 9,
        username: "bo",
        full_name: None::<&str>,
        avatar_url: None::<&str>,
        user_id: None::<laravel::str::Uuid>
    })
    .await
    .unwrap();
    create!(Translator {
        project_id: 0,
        crowdin_user_id: 9,
        language_code: "pt-PT",
        translated: 1,
        approved: 0,
        voted: 0
    })
    .await
    .unwrap();

    let data = crowdin::locale_data("pt").await.unwrap();

    assert_eq!(data["credits"][0]["displayName"], "bo");
    assert_eq!(data["progress"], serde_json::Value::Null);
}
