//! Topic scorer backed by the local embedding service (ruri-v3-30m).
//! Centroids come from the example sentences in nosmon-core's topics.toml.
//! When the service is unreachable it falls back to the keyword dictionary.

use std::collections::BTreeMap;
use std::time::Duration;

use anyhow::{Context, Result};
use nosmon_art::Element;
use nosmon_core::topic::{KeywordScorer, TopicScorer};
use nosmon_core::types::element_from_key;
use serde::{Deserialize, Serialize};

use crate::config::TopicConfig;

const TOPICS_TOML: &str = include_str!("../../nosmon-core/data/topics.toml");

#[derive(Deserialize)]
struct ExampleFile {
    examples: BTreeMap<String, Vec<String>>,
}

/// Example sentences per element from topics.toml.
pub fn topic_examples() -> Vec<(Element, Vec<String>)> {
    let f: ExampleFile = toml::from_str(TOPICS_TOML).expect("topics.toml has [examples]");
    f.examples
        .into_iter()
        .filter_map(|(k, v)| Some((element_from_key(&k)?, v)))
        .collect()
}

#[derive(Serialize)]
struct EmbedRequest<'a> {
    texts: &'a [&'a str],
}

#[derive(Deserialize)]
struct EmbedResponse {
    vectors: Vec<Vec<f32>>,
}

/// POST {base}/embed {texts:[...]} → {vectors:[...]}.
#[derive(Clone)]
pub struct EmbedClient {
    url: String,
    agent: ureq::Agent,
}

impl EmbedClient {
    pub fn new(base: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(5)))
            .build()
            .new_agent();
        EmbedClient {
            url: format!("{}/embed", base.trim_end_matches('/')),
            agent,
        }
    }

    pub fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let resp: EmbedResponse = self
            .agent
            .post(&self.url)
            .send_json(EmbedRequest { texts })
            .context("embed service unreachable")?
            .body_mut()
            .read_json()
            .context("embed service returned bad JSON")?;
        anyhow::ensure!(
            resp.vectors.len() == texts.len(),
            "embed service returned {} vectors for {} texts",
            resp.vectors.len(),
            texts.len()
        );
        Ok(resp.vectors)
    }
}

fn normalize(v: &mut [f32]) {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 0.0 {
        v.iter_mut().for_each(|x| *x /= n);
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Embedding scorer: cosine similarity to per-element centroids.
pub struct EmbedScorer {
    client: EmbedClient,
    centroids: Vec<(Element, Vec<f32>)>,
    cfg: TopicConfig,
}

impl EmbedScorer {
    /// Embeds the examples and averages them per element.
    pub fn build(client: EmbedClient, cfg: TopicConfig) -> Result<Self> {
        let mut centroids = Vec::new();
        for (element, examples) in topic_examples() {
            let texts: Vec<&str> = examples.iter().map(String::as_str).collect();
            let vectors = client.embed(&texts)?;
            let dim = vectors.first().map_or(0, Vec::len);
            let mut mean = vec![0f32; dim];
            for mut v in vectors {
                normalize(&mut v);
                mean.iter_mut().zip(&v).for_each(|(m, x)| *m += x);
            }
            normalize(&mut mean);
            centroids.push((element, mean));
        }
        Ok(EmbedScorer {
            client,
            centroids,
            cfg,
        })
    }

    pub fn similarities(&self, text: &str) -> Result<Vec<(Element, f32)>> {
        let mut v = self.client.embed(&[text])?.remove(0);
        normalize(&mut v);
        Ok(self
            .centroids
            .iter()
            .map(|(e, c)| (*e, dot(&v, c)))
            .collect())
    }
}

/// Picks the element when the best similarity clears the threshold and
/// leads the runner-up by the margin. Points are the similarity.
pub fn decide(sims: &[(Element, f32)], cfg: TopicConfig) -> Vec<(Element, f32)> {
    let mut sorted = sims.to_vec();
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
    let Some(&(e, best)) = sorted.first() else {
        return Vec::new();
    };
    let second = sorted.get(1).map_or(f32::MIN, |r| r.1);
    if best > cfg.threshold && best - second >= cfg.margin {
        vec![(e, best)]
    } else {
        Vec::new()
    }
}

/// Embeddings when available, keyword dictionary otherwise.
pub struct HybridScorer {
    pub embed: Option<EmbedScorer>,
}

impl HybridScorer {
    /// Tries the embedding service once at start-up.
    pub fn connect(url: &str, cfg: TopicConfig) -> Self {
        match EmbedScorer::build(EmbedClient::new(url), cfg) {
            Ok(s) => HybridScorer { embed: Some(s) },
            Err(e) => {
                tracing::warn!("topic: embedding service unavailable, using keywords: {e:#}");
                HybridScorer { embed: None }
            }
        }
    }
}

impl TopicScorer for HybridScorer {
    fn score(&self, text: &str) -> Vec<(Element, f32)> {
        if let Some(s) = &self.embed {
            match s.similarities(text) {
                Ok(sims) => return decide(&sims, s.cfg),
                Err(e) => tracing::warn!("topic: embedding failed, using keywords: {e:#}"),
            }
        }
        KeywordScorer.score(text)
    }
}
