use assets::fetch::Http;
use assets::gamedata::Variables;

use super::bundle::Bundle;

const CONFIGURATION: &str = "configuration-com";
const COMMON_CONFIGURATION: &str = "common_configuration";

pub async fn load_configuration(http: &Http, root: &str) -> Result<Variables, String> {
    let bundle = Bundle::load(http, root, CONFIGURATION).await?;
    Ok(Variables::parse(&bundle.text(http, COMMON_CONFIGURATION).await?))
}
