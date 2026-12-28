use serde_json::Value;

const MANIFESTS: [&str; 2] = ["html-windows", "html-osx"];
const VERSIONS: [&str; 2] = ["html-windows-version", "html-osx-version"];
const RELEASE_ID: &str = "releaseId";

pub fn is_valid(release: &str) -> bool {
    let Some((major, rest)) = release.split_once('_') else {
        return false;
    };
    !major.is_empty()
        && major.bytes().all(|byte| byte.is_ascii_digit())
        && !rest.is_empty()
        && rest.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

pub fn major(release: &str) -> Option<&str> {
    is_valid(release).then(|| release.split_once('_').map(|(major, _)| major)).flatten()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientUrls {
    pub manifest: Option<String>,
    pub stated: Option<String>,
}

impl ClientUrls {
    pub fn read(urls: &Value) -> Self {
        let text = |names: [&str; 2]| names.into_iter().find_map(|name| urls.get(name)).and_then(Value::as_str);
        Self {
            manifest: text(MANIFESTS).filter(|url| url.starts_with("https://")).map(str::to_owned),
            stated: text(VERSIONS).filter(|release| is_valid(release)).map(str::to_owned),
        }
    }
}

pub fn of_manifest(manifest: &Value) -> Option<String> {
    manifest.get(RELEASE_ID).and_then(Value::as_str).filter(|release| is_valid(release)).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_addresses_of_the_client_name_its_release() {
        let urls = ClientUrls::read(&json!({ "html-windows": "https://cdn.test/a.json", "html-osx-version": "201_fixture-js-a" }));
        assert_eq!(urls.manifest.as_deref(), Some("https://cdn.test/a.json"));
        assert_eq!(urls.stated.as_deref(), Some("201_fixture-js-a"));
        let unsafe_ones = json!({ "html-windows": "http://cdn.test/a.json", "html-windows-version": "../201" });
        assert_eq!(ClientUrls::read(&unsafe_ones), ClientUrls::default());
        assert_eq!(of_manifest(&json!({ "releaseId": "202_fixture-js-b" })).as_deref(), Some("202_fixture-js-b"));
        assert_eq!(of_manifest(&json!({ "releaseId": "202" })), None);
    }

    #[test]
    fn a_release_begins_with_its_number() {
        assert_eq!(major("202_fixture-js-abc"), Some("202"));
        assert_eq!((major("../202_fixture"), major("202_fixture/extra"), major("202")), (None, None, None));
    }
}
