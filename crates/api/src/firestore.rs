use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use frank_types::{
    Achievement, Coordinates, Education, Interest, Skill, SkillByCategory, Travel, Work,
};
use gcp_auth::TokenProvider;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiError;

const DEFAULT_BASE_URL: &str = "https://firestore.googleapis.com/v1";
const DATASTORE_SCOPE: &str = "https://www.googleapis.com/auth/datastore";

#[derive(Clone)]
enum FirestoreAuth {
    Emulator,
    Gcp(Arc<dyn TokenProvider>),
}

#[derive(Clone)]
pub struct FirestoreService {
    http: Client,
    base_url: String,
    project_id: String,
    auth: FirestoreAuth,
}

#[derive(Debug, Deserialize)]
struct RunQueryEntry {
    document: Option<FirestoreDocument>,
}

#[derive(Debug, Deserialize)]
struct FirestoreDocument {
    fields: Option<BTreeMap<String, FirestoreValue>>,
}

#[derive(Debug, Deserialize)]
struct FirestoreValue {
    #[serde(rename = "stringValue")]
    string: Option<String>,
    #[serde(rename = "integerValue")]
    integer: Option<String>,
    #[serde(rename = "doubleValue")]
    double: Option<f64>,
    #[serde(rename = "timestampValue")]
    timestamp: Option<DateTime<Utc>>,
    #[serde(rename = "geoPointValue")]
    geo_point: Option<GeoPointValue>,
    #[serde(rename = "arrayValue")]
    array: Option<ArrayValue>,
    #[serde(rename = "mapValue")]
    map: Option<MapValue>,
}

#[derive(Debug, Deserialize)]
struct GeoPointValue {
    latitude: f64,
    longitude: f64,
}

#[derive(Debug, Deserialize)]
struct ArrayValue {
    values: Option<Vec<FirestoreValue>>,
}

#[derive(Debug, Deserialize)]
struct MapValue {
    fields: Option<BTreeMap<String, FirestoreValue>>,
}

impl FirestoreService {
    /// Initializes Firestore REST client from environment variables / GCP ADC.
    ///
    /// # Errors
    /// Returns [`ApiError::Auth`] if GCP ADC or project ID resolution fails.
    pub async fn from_env() -> Result<Self, ApiError> {
        let get_var = |key: &str| std::env::var(key).ok();
        if let Some(service) = Self::emulator_from_lookup(get_var) {
            return Ok(service);
        }

        let env_project = resolve_env_project(get_var);

        let provider = gcp_auth::provider()
            .await
            .map_err(|e| ApiError::Auth(e.to_string()))?;

        let project_id = match env_project {
            Some(id) => id,
            None => provider
                .project_id()
                .await
                .map_err(|e| ApiError::Auth(format!("failed to resolve GCP project ID: {e}")))?
                .to_string(),
        };

        Ok(Self {
            http: Client::new(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            project_id,
            auth: FirestoreAuth::Gcp(provider),
        })
    }

    fn emulator_from_lookup(get_var: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let host = get_var("FIRESTORE_EMULATOR_HOST").filter(|s| !s.is_empty())?;
        let trimmed = host.trim_end_matches('/');
        let base_url = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            format!("{trimmed}/v1")
        } else {
            format!("http://{trimmed}/v1")
        };
        let project_id = resolve_env_project(get_var).unwrap_or_else(|| "demo-project".to_owned());

        Some(Self {
            http: Client::new(),
            base_url,
            project_id,
            auth: FirestoreAuth::Emulator,
        })
    }

    /// Creates an unauthenticated client pointing at a custom base URL (for tests/emulator).
    #[must_use]
    pub fn with_base_url(base_url: impl Into<String>, project_id: impl Into<String>) -> Self {
        let http = Client::builder()
            .no_proxy()
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            http,
            base_url: base_url.into(),
            project_id: project_id.into(),
            auth: FirestoreAuth::Emulator,
        }
    }

    /// Fetches all education entries ordered by `dateIn` descending.
    ///
    /// # Errors
    /// Returns [`ApiError`] if the Firestore query fails or a document is malformed.
    pub async fn get_educations(&self) -> Result<Vec<Education>, ApiError> {
        let docs = self.run_query("education", "dateIn", "DESCENDING").await?;
        docs.iter().map(decode_education).collect()
    }

    /// Fetches all interest entries ordered by `order` ascending.
    ///
    /// # Errors
    /// Returns [`ApiError`] if the Firestore query fails or a document is malformed.
    pub async fn get_interests(&self) -> Result<Vec<Interest>, ApiError> {
        let docs = self.run_query("interest", "order", "ASCENDING").await?;
        docs.iter().map(decode_interest).collect()
    }

    /// Fetches all skill categories ordered by `order` ascending, sorting skills by `level` descending.
    ///
    /// # Errors
    /// Returns [`ApiError`] if the Firestore query fails or a document is malformed.
    pub async fn get_skills(&self) -> Result<Vec<SkillByCategory>, ApiError> {
        let docs = self.run_query("skill", "order", "ASCENDING").await?;
        docs.into_iter().map(decode_skill_category).collect()
    }

    /// Fetches all travel entries ordered by `order` ascending.
    ///
    /// # Errors
    /// Returns [`ApiError`] if the Firestore query fails or a document is malformed.
    pub async fn get_travels(&self) -> Result<Vec<Travel>, ApiError> {
        let docs = self.run_query("travel", "order", "ASCENDING").await?;
        docs.iter().map(decode_travel).collect()
    }

    /// Fetches all work entries ordered by `dateIn` descending.
    ///
    /// # Errors
    /// Returns [`ApiError`] if the Firestore query fails or a document is malformed.
    pub async fn get_works(&self) -> Result<Vec<Work>, ApiError> {
        let docs = self.run_query("work", "dateIn", "DESCENDING").await?;
        docs.into_iter().map(decode_work).collect()
    }

    async fn run_query(
        &self,
        collection_id: &str,
        order_field: &str,
        direction: &str,
    ) -> Result<Vec<BTreeMap<String, FirestoreValue>>, ApiError> {
        let url = format!(
            "{}/projects/{}/databases/(default)/documents:runQuery",
            self.base_url.trim_end_matches('/'),
            self.project_id
        );

        let body = json!({
            "structuredQuery": {
                "from": [{ "collectionId": collection_id }],
                "orderBy": [{
                    "field": { "fieldPath": order_field },
                    "direction": direction
                }]
            }
        });

        let mut req = self.http.post(&url).json(&body);
        if let FirestoreAuth::Gcp(provider) = &self.auth {
            let token = provider
                .token(&[DATASTORE_SCOPE])
                .await
                .map_err(|e| ApiError::Auth(e.to_string()))?;
            req = req.bearer_auth(token.as_str());
        }

        let response = req.send().await?;
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(ApiError::Firestore {
                status: status.as_u16(),
                body: text,
            });
        }

        let entries: Vec<RunQueryEntry> = response.json().await?;
        Ok(entries
            .into_iter()
            .filter_map(|entry| entry.document.and_then(|doc| doc.fields))
            .collect())
    }
}

fn resolve_env_project(get_var: impl Fn(&str) -> Option<String>) -> Option<String> {
    get_var("GOOGLE_CLOUD_PROJECT")
        .filter(|s| !s.is_empty())
        .or_else(|| get_var("GCP_PROJECT").filter(|s| !s.is_empty()))
}

fn required_string(
    fields: &BTreeMap<String, FirestoreValue>,
    key: &str,
) -> Result<String, ApiError> {
    fields
        .get(key)
        .and_then(|v| v.string.clone())
        .ok_or_else(|| ApiError::Decode(format!("missing string field '{key}'")))
}

fn optional_string(fields: &BTreeMap<String, FirestoreValue>, key: &str) -> Option<String> {
    fields.get(key).and_then(|v| v.string.clone())
}

fn required_timestamp(
    fields: &BTreeMap<String, FirestoreValue>,
    key: &str,
) -> Result<DateTime<Utc>, ApiError> {
    fields
        .get(key)
        .and_then(|v| v.timestamp)
        .ok_or_else(|| ApiError::Decode(format!("missing timestamp field '{key}'")))
}

fn optional_timestamp(
    fields: &BTreeMap<String, FirestoreValue>,
    key: &str,
) -> Option<DateTime<Utc>> {
    fields.get(key).and_then(|v| v.timestamp)
}

fn optional_number(fields: &BTreeMap<String, FirestoreValue>, key: &str) -> Option<f64> {
    let value = fields.get(key)?;
    value
        .double
        .or_else(|| value.integer.as_deref()?.parse::<f64>().ok())
}

fn decode_education(fields: &BTreeMap<String, FirestoreValue>) -> Result<Education, ApiError> {
    Ok(Education {
        date_in: required_timestamp(fields, "dateIn")?,
        date_out: required_timestamp(fields, "dateOut")?,
        diploma: required_string(fields, "diploma")?,
        extra: optional_string(fields, "extra"),
        image: required_string(fields, "image")?,
        name: required_string(fields, "name")?,
        place: required_string(fields, "place")?,
        short_description: required_string(fields, "shortDescription")?,
        website: required_string(fields, "website")?,
    })
}

fn decode_interest(fields: &BTreeMap<String, FirestoreValue>) -> Result<Interest, ApiError> {
    Ok(Interest {
        description: optional_string(fields, "description"),
        label: required_string(fields, "label")?,
    })
}

fn decode_skill(value: FirestoreValue) -> Result<Skill, ApiError> {
    let fields = value
        .map
        .and_then(|m| m.fields)
        .ok_or_else(|| ApiError::Decode("expected map value for skill".to_owned()))?;
    Ok(Skill {
        description: optional_string(&fields, "description"),
        label: required_string(&fields, "label")?,
        level: optional_number(&fields, "level"),
    })
}

fn decode_skill_category(
    mut fields: BTreeMap<String, FirestoreValue>,
) -> Result<SkillByCategory, ApiError> {
    let label = required_string(&fields, "label")?;
    let mut skills = fields
        .remove("skills")
        .and_then(|v| v.array)
        .and_then(|a| a.values)
        .unwrap_or_default()
        .into_iter()
        .map(decode_skill)
        .collect::<Result<Vec<_>, _>>()?;

    skills.sort_by(|a, b| b.level.unwrap_or(0.0).total_cmp(&a.level.unwrap_or(0.0)));

    Ok(SkillByCategory { label, skills })
}

fn decode_travel(fields: &BTreeMap<String, FirestoreValue>) -> Result<Travel, ApiError> {
    let geo = fields
        .get("coordinates")
        .and_then(|v| v.geo_point.as_ref())
        .ok_or_else(|| ApiError::Decode("missing geoPoint field 'coordinates'".to_owned()))?;
    Ok(Travel {
        coordinates: Coordinates {
            latitude: geo.latitude,
            longitude: geo.longitude,
        },
        place: required_string(fields, "place")?,
    })
}

fn decode_achievement(value: FirestoreValue) -> Result<Achievement, ApiError> {
    let mut fields = value
        .map
        .and_then(|m| m.fields)
        .ok_or_else(|| ApiError::Decode("expected map value for achievement".to_owned()))?;
    let description = required_string(&fields, "description")?;
    let highlights = fields
        .remove("highlights")
        .and_then(|v| v.array)
        .and_then(|a| a.values)
        .map(|items| items.into_iter().filter_map(|item| item.string).collect());
    Ok(Achievement {
        description,
        highlights,
    })
}

fn decode_work(mut fields: BTreeMap<String, FirestoreValue>) -> Result<Work, ApiError> {
    let achievements = fields
        .remove("achievements")
        .and_then(|v| v.array)
        .and_then(|a| a.values)
        .unwrap_or_default()
        .into_iter()
        .map(decode_achievement)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Work {
        achievements,
        company: required_string(&fields, "company")?,
        date_in: required_timestamp(&fields, "dateIn")?,
        date_out: optional_timestamp(&fields, "dateOut"),
        description: required_string(&fields, "description")?,
        image: required_string(&fields, "image")?,
        place: required_string(&fields, "place")?,
        title: required_string(&fields, "title")?,
        website: required_string(&fields, "website")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup_from<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            pairs
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    fn string_value(value: &str) -> FirestoreValue {
        FirestoreValue {
            string: Some(value.to_owned()),
            integer: None,
            double: None,
            timestamp: None,
            geo_point: None,
            array: None,
            map: None,
        }
    }

    fn integer_value(value: &str) -> FirestoreValue {
        FirestoreValue {
            string: None,
            integer: Some(value.to_owned()),
            double: None,
            timestamp: None,
            geo_point: None,
            array: None,
            map: None,
        }
    }

    fn timestamp_value(value: DateTime<Utc>) -> FirestoreValue {
        FirestoreValue {
            string: None,
            integer: None,
            double: None,
            timestamp: Some(value),
            geo_point: None,
            array: None,
            map: None,
        }
    }

    fn array_value(values: Vec<FirestoreValue>) -> FirestoreValue {
        FirestoreValue {
            string: None,
            integer: None,
            double: None,
            timestamp: None,
            geo_point: None,
            array: Some(ArrayValue {
                values: Some(values),
            }),
            map: None,
        }
    }

    #[test]
    fn emulator_from_lookup_handles_bare_host_and_default_project() {
        let svc = FirestoreService::emulator_from_lookup(lookup_from(&[(
            "FIRESTORE_EMULATOR_HOST",
            "localhost:8080",
        )]))
        .expect("emulator service");
        assert_eq!(svc.base_url, "http://localhost:8080/v1");
        assert_eq!(svc.project_id, "demo-project");
        assert!(matches!(svc.auth, FirestoreAuth::Emulator));
    }

    #[test]
    fn emulator_from_lookup_handles_http_scheme_and_google_cloud_project() {
        let svc = FirestoreService::emulator_from_lookup(lookup_from(&[
            ("FIRESTORE_EMULATOR_HOST", "http://127.0.0.1:8080/"),
            ("GOOGLE_CLOUD_PROJECT", "my-project"),
        ]))
        .expect("emulator service");
        assert_eq!(svc.base_url, "http://127.0.0.1:8080/v1");
        assert_eq!(svc.project_id, "my-project");
    }

    #[test]
    fn emulator_from_lookup_handles_https_scheme_and_gcp_project() {
        let svc = FirestoreService::emulator_from_lookup(lookup_from(&[
            ("FIRESTORE_EMULATOR_HOST", "https://emulator.local/"),
            ("GCP_PROJECT", "fallback-project"),
        ]))
        .expect("emulator service");
        assert_eq!(svc.base_url, "https://emulator.local/v1");
        assert_eq!(svc.project_id, "fallback-project");
    }

    #[test]
    fn emulator_from_lookup_returns_none_when_unset_or_empty() {
        assert!(FirestoreService::emulator_from_lookup(lookup_from(&[])).is_none());
        assert!(
            FirestoreService::emulator_from_lookup(lookup_from(&[("FIRESTORE_EMULATOR_HOST", "")]))
                .is_none()
        );
    }

    #[test]
    fn decode_education_rejects_missing_required_fields() {
        let err = decode_education(&BTreeMap::new()).unwrap_err();
        assert!(err.to_string().contains("missing timestamp field 'dateIn'"));

        let mut fields = BTreeMap::new();
        fields.insert("dateIn".to_owned(), timestamp_value(Utc::now()));
        fields.insert("dateOut".to_owned(), timestamp_value(Utc::now()));
        let err = decode_education(&fields).unwrap_err();
        assert!(err.to_string().contains("missing string field 'diploma'"));
    }

    #[test]
    fn decode_interest_rejects_missing_label() {
        let err = decode_interest(&BTreeMap::new()).unwrap_err();
        assert!(err.to_string().contains("missing string field 'label'"));
    }

    #[test]
    fn decode_skill_category_defaults_missing_skills_and_rejects_non_map() {
        let mut fields = BTreeMap::new();
        fields.insert("label".to_owned(), string_value("Empty"));
        let category = decode_skill_category(fields).expect("empty skill category");
        assert_eq!(category.label, "Empty");
        assert!(category.skills.is_empty());

        let mut bad = BTreeMap::new();
        bad.insert("label".to_owned(), string_value("Bad"));
        bad.insert("skills".to_owned(), array_value(vec![string_value("nope")]));
        let err = decode_skill_category(bad).unwrap_err();
        assert!(err.to_string().contains("expected map value for skill"));
    }

    #[test]
    fn decode_travel_rejects_missing_coordinates() {
        let mut fields = BTreeMap::new();
        fields.insert("place".to_owned(), string_value("Paris"));
        let err = decode_travel(&fields).unwrap_err();
        assert!(
            err.to_string()
                .contains("missing geoPoint field 'coordinates'")
        );
    }

    #[test]
    fn decode_work_defaults_missing_achievements_and_rejects_non_map() {
        let mut fields = BTreeMap::new();
        fields.insert("company".to_owned(), string_value("Acme"));
        fields.insert("dateIn".to_owned(), timestamp_value(Utc::now()));
        fields.insert("description".to_owned(), string_value("Desc"));
        fields.insert("image".to_owned(), string_value("img.png"));
        fields.insert("place".to_owned(), string_value("Paris"));
        fields.insert("title".to_owned(), string_value("Engineer"));
        fields.insert("website".to_owned(), string_value("https://acme.example"));
        let work = decode_work(fields).expect("work without achievements");
        assert!(work.achievements.is_empty());

        let mut bad = BTreeMap::new();
        bad.insert(
            "achievements".to_owned(),
            array_value(vec![string_value("nope")]),
        );
        let err = decode_work(bad).unwrap_err();
        assert!(
            err.to_string()
                .contains("expected map value for achievement")
        );
    }

    #[test]
    fn optional_number_returns_none_for_unparseable_integer() {
        let mut fields = BTreeMap::new();
        fields.insert("level".to_owned(), integer_value("not-a-number"));
        assert_eq!(optional_number(&fields, "level"), None);
    }
}
