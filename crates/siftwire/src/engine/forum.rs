use std::collections::HashSet;

use anyhow::Result;
use feed_url::Url;

use crate::contract::BriefItem;
use crate::storage::Store;

use super::dedup::{ClassifiedItems, suppressed_item};

fn thread_key(item: &BriefItem) -> Option<String> {
    if !matches!(item.section.as_str(), "forums" | "health_community") {
        return None;
    }
    url_key(&item.url)
}

fn url_key(value: &str) -> Option<String> {
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let host = url.host_str()?;
    let domain = host.strip_prefix("www.").unwrap_or(host);
    let prefix = match domain {
        "glp1forum.com" => "/threads/",
        "thinksteroids.com" => "/community/threads/",
        _ => return Some(url.into()),
    };
    if url.port().is_none()
        && let Some(thread) = url.path().strip_prefix(prefix)
        && let Some(id) = thread
            .split('/')
            .next()
            .and_then(|slug| slug.rsplit('.').next())
        && !id.is_empty()
        && id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Some(format!("{domain}/threads/{id}"));
    }
    Some(url.into())
}

pub fn suppress_delivered_forum_threads(items: &mut ClassifiedItems, store: &Store) -> Result<()> {
    if !items
        .candidates
        .iter()
        .any(|item| thread_key(&item.brief_item).is_some())
    {
        return Ok(());
    }
    let sent: HashSet<_> = store
        .sent_feed_urls()?
        .iter()
        .filter_map(|url| url_key(url))
        .collect();
    items.candidates.retain(|item| {
        let repeated = thread_key(&item.brief_item).is_some_and(|key| sent.contains(&key));
        if repeated {
            items.suppressed.push(suppressed_item(
                &item.brief_item,
                "previously_sent_forum_thread",
            ));
        }
        !repeated
    });
    Ok(())
}
