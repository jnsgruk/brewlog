use rustls::{NamedGroup, crypto::aws_lc_rs};

#[test]
fn aws_lc_prefers_hybrid_ml_kem() {
    let provider = aws_lc_rs::default_provider();
    assert_eq!(
        provider.kx_groups.first().map(|group| group.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    assert!(
        provider
            .kx_groups
            .iter()
            .any(|group| group.name() == NamedGroup::X25519)
    );
}

#[tokio::test]
#[ignore = "requires network access to Cloudflare's post-quantum test endpoint"]
async fn outbound_https_negotiates_hybrid_ml_kem() -> anyhow::Result<()> {
    let trace = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?
        .get("https://pq.cloudflareresearch.com/cdn-cgi/trace")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    assert!(
        trace.lines().any(|line| line == "kex=X25519MLKEM768"),
        "expected hybrid ML-KEM key exchange, got {trace}"
    );
    Ok(())
}
