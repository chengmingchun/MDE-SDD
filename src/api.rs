use reqwest::Client;
use tokio::sync::OnceCell;

pub static HTTP_CLIENT: OnceCell<Client> = OnceCell::const_new();

pub async fn get_client() -> &'static Client {
    HTTP_CLIENT.get_or_init(|| async { Client::new() }).await
}

pub async fn convert_prd_to_yaml(base_url: &str, model: &str, prd: &str) -> String {
    let _client = get_client().await;
    // Simulate API call to the actual backend integrating Claude/LLM and generating SDD Spec
    tokio::time::sleep(tokio::time::Duration::from_millis(1500)).await;
    
    // Fallback Mock representation
    let mock_yaml = format!(
"---
apiVersion: sdd.mde/v1
kind: Specification
metadata:
  name: dynamic-feature
  generatedBy: {}
  endpoint: {}
spec:
  summary: |
    {}
  entities:
    - UserAccount:
        fields:
          id: UUID
          email: String
          verified: Boolean
  contracts:
    - SignupEndpoint:
        method: POST
        path: /api/v1/signup
        request:
          body:
            email: required string
            password: required string
        response:
          200: UserAccount
  assertions:
    - User flow MUST require verification before allowing active session.
    - System MUST prevent duplicate email registrations.
", model, base_url, prd.lines().next().unwrap_or(""));
    
    mock_yaml
}
