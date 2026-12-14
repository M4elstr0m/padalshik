use super::{finding::Finding, http::Http, http::parallel_map, record};
use crate::model::Package;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const API: &str = "https://api.osv.dev/v1";
const BATCH: usize = 1000;

type Query = (String, String);

pub fn scan(
    http: &Http,
    ecosystem: &str,
    packages: &[&Package],
    warnings: &mut Vec<String>,
) -> Result<Vec<Finding>, String> {
    let queries: BTreeSet<Query> = packages
        .iter()
        .map(|p| (p.source_name.clone(), p.source_version.clone()))
        .collect();
    let locations: BTreeMap<Query, &[String]> = packages
        .iter()
        .map(|p| {
            (
                (p.source_name.clone(), p.source_version.clone()),
                p.locations.as_slice(),
            )
        })
        .collect();
    let matches = matching_ids(http, ecosystem, queries.into_iter().collect())?;
    let ids: BTreeSet<&String> = matches.values().flatten().collect();
    let fetched = parallel_map(ids.into_iter().collect(), |id: &String| {
        (id.clone(), http.get(&format!("{API}/vulns/{id}")))
    });
    let mut records = BTreeMap::new();
    for (id, result) in fetched {
        match result {
            Ok(record) => drop(records.insert(id, record)),
            Err(error) => warnings.push(error),
        }
    }
    Ok(findings(ecosystem, &matches, &records, &locations))
}

fn matching_ids(
    http: &Http,
    ecosystem: &str,
    queries: Vec<Query>,
) -> Result<BTreeMap<Query, Vec<String>>, String> {
    let mut pending: Vec<(Query, Option<String>)> =
        queries.into_iter().map(|query| (query, None)).collect();
    let mut matches: BTreeMap<Query, Vec<String>> = BTreeMap::new();
    while !pending.is_empty() {
        let batch: Vec<_> = pending.drain(..pending.len().min(BATCH)).collect();
        let body: Vec<Value> = batch
            .iter()
            .map(|((name, version), token)| {
                let package = json!({"name": name, "ecosystem": ecosystem});
                let mut query = json!({"package": package, "version": version});
                if let Some(token) = token {
                    query["page_token"] = json!(token);
                }
                query
            })
            .collect();
        let response = http.post(&format!("{API}/querybatch"), &json!({"queries": body}))?;
        let results = response["results"]
            .as_array()
            .filter(|results| results.len() == batch.len())
            .ok_or("OSV returned an unexpected batch response")?;
        for ((query, _), result) in batch.into_iter().zip(results) {
            let ids = result["vulns"].as_array().into_iter().flatten();
            let ids = ids.filter_map(|vuln| vuln["id"].as_str().map(str::to_owned));
            matches.entry(query.clone()).or_default().extend(ids);
            if let Some(token) = result["next_page_token"].as_str() {
                pending.push((query, Some(token.to_owned())));
            }
        }
    }
    Ok(matches)
}

fn findings(
    ecosystem: &str,
    matches: &BTreeMap<Query, Vec<String>>,
    records: &BTreeMap<String, Value>,
    locations: &BTreeMap<Query, &[String]>,
) -> Vec<Finding> {
    let mut found: BTreeMap<(String, &Query), Finding> = BTreeMap::new();
    for (query, ids) in matches {
        let (package, installed) = query;
        for record in ids.iter().filter_map(|id| records.get(id)) {
            if !record["withdrawn"].is_null() {
                continue;
            }
            let advisory = record["id"].as_str().unwrap_or_default().to_owned();
            let mut cves = record::cve_ids(record);
            if cves.is_empty() {
                cves.push(advisory.clone());
            }
            for cve in cves {
                let finding = found.entry((cve.clone(), query)).or_insert(Finding {
                    cve,
                    package: package.clone(),
                    installed: installed.clone(),
                    advisory: advisory.clone(),
                    summary: record::summary(record),
                    weaknesses: record::weaknesses(record),
                    locations: locations.get(query).map(|l| l.to_vec()).unwrap_or_default(),
                    minor: true,
                    ..Finding::default()
                });
                finding.cvss = finding.cvss.or(record::cvss_score(record));
                finding.vector = finding.vector.take().or_else(|| record::vector(record));
                finding.known_since = finding
                    .known_since
                    .take()
                    .or_else(|| record::published(record));
                let fixed = record::fixed_version(record, ecosystem, package);
                finding.fixed = finding.fixed.take().or(fixed);
                finding.minor &= record::minor(record, ecosystem, package);
            }
        }
    }
    found.into_values().collect()
}
