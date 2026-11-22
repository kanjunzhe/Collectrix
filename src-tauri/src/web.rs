use reqwest::Client;
use scraper::{Html, Selector};
use serde::Serialize;

const WEB_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36";

#[derive(Debug, Serialize, Default)]
pub struct GithubRelease {
    pub tag_name: String,
    pub name: Option<String>,
    pub html_url: String,
    pub published_at: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Serialize, Default)]
pub struct GithubIssue {
    pub number: i64,
    pub title: String,
    pub state: String,
    pub html_url: String,
    pub user: Option<String>,
    pub created_at: Option<String>,
    pub comments: i64,
}

#[derive(Debug, Serialize, Default)]
pub struct GithubInfo {
    pub full_name: String,
    pub owner: Option<String>,
    pub avatar_url: Option<String>,
    pub description: Option<String>,
    pub language: Option<String>,
    pub stars: i64,
    pub forks: i64,
    pub watchers: i64,
    pub issues: i64,
    pub license: Option<String>,
    pub homepage: Option<String>,
    pub default_branch: String,
    pub archived: bool,
    pub topics: Vec<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub pushed_at: Option<String>,
    pub html_url: String,
    pub release: Option<GithubRelease>,
    pub recent_issues: Vec<GithubIssue>,
}

#[derive(Debug, Serialize)]
pub struct WebPage {
    pub title: String,
    pub author: Option<String>,
    pub cover_url: Option<String>,
    pub description: Option<String>,
    pub content_html: String,
    pub publish_time: Option<String>,
    pub site_name: String,
    pub github: Option<GithubInfo>,
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn is_github_repo(url: &str) -> Option<(String, String)> {
    let parsed = url::Url::parse(url)
        .ok()
        .or_else(|| url::Url::parse(&format!("https://{url}")).ok())?;
    if parsed.host_str()? != "github.com" && parsed.host_str()? != "www.github.com" {
        return None;
    }
    let parts: Vec<&str> = parsed.path_segments()?.filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    Some((
        parts[0].to_string(),
        parts[1].trim_end_matches(".git").to_string(),
    ))
}

pub async fn fetch_page(url: &str) -> Result<WebPage, String> {
    fetch_page_with_token(url, None).await
}

pub async fn fetch_page_with_token(
    url: &str,
    token: Option<&str>,
) -> Result<WebPage, String> {
    if let Some((owner, repo)) = is_github_repo(url) {
        if let Ok(page) = fetch_github_page(&owner, &repo, token).await {
            return Ok(page);
        }
    }
    fetch_html_page(url).await
}

async fn fetch_github_page(
    owner: &str,
    repo: &str,
    token: Option<&str>,
) -> Result<WebPage, String> {
    let client = Client::builder()
        .user_agent("Collectrix")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let mut repo_request = client
        .get(format!("https://api.github.com/repos/{owner}/{repo}"))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = token.filter(|value| !value.trim().is_empty()) {
        repo_request = repo_request.bearer_auth(token.trim());
    }
    let json: serde_json::Value = repo_request
        .send()
        .await
        .map_err(|e| format!("连接 GitHub API 失败：{e}。请检查网络、代理、DNS 或系统证书"))?
        .json()
        .await
        .map_err(|e| format!("解析 GitHub 仓库数据失败：{e}"))?;
    if !json["full_name"].is_string() {
        return Err("GitHub 接口未返回仓库信息".into());
    }

    let full_name = json["full_name"].as_str().unwrap_or(repo).to_string();
    let description = json["description"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(String::from);
    let author = json["owner"]["login"].as_str().map(String::from);
    let avatar_url = json["owner"]["avatar_url"].as_str().map(String::from);
    // GitHub 没有仓库头像，使用仓库社交预览图，避免把作者头像当成项目图标。
    let cover_url = Some(format!(
        "https://opengraph.githubassets.com/1/{full_name}"
    ));
    let language = json["language"]
        .as_str()
        .filter(|value| !value.is_empty())
        .map(String::from);
    let stars = json["stargazers_count"].as_i64().unwrap_or(0);
    let forks = json["forks_count"].as_i64().unwrap_or(0);
    let watchers = json["subscribers_count"]
        .as_i64()
        .or_else(|| json["watchers_count"].as_i64())
        .unwrap_or(0);
    let issues = json["open_issues_count"].as_i64().unwrap_or(0);
    let homepage = json["homepage"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(String::from);
    let updated_at = json["updated_at"].as_str().map(String::from);
    let created_at = json["created_at"].as_str().map(String::from);
    let pushed_at = json["pushed_at"].as_str().map(String::from);
    let default_branch = json["default_branch"].as_str().unwrap_or("main").to_string();
    let archived = json["archived"].as_bool().unwrap_or(false);
    let topics = json["topics"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let license = json["license"]["spdx_id"]
        .as_str()
        .filter(|value| *value != "NOASSERTION")
        .or_else(|| json["license"]["name"].as_str())
        .map(String::from);
    let html_url = json["html_url"]
        .as_str()
        .map(String::from)
        .unwrap_or_else(|| format!("https://github.com/{full_name}"));

    let content_html = match fetch_github_readme(&client, owner, repo, token).await {
        Ok(readme) if !readme.trim().is_empty() => readme,
        _ => description
            .as_ref()
            .map(|text| format!("<p>{}</p>", escape_html(text)))
            .unwrap_or_else(|| "<p>该仓库没有 README。</p>".into()),
    };

    let (release, recent_issues) = fetch_github_extras(&client, owner, repo, token).await;
    let github = GithubInfo {
        full_name: full_name.clone(),
        owner: author.clone(),
        avatar_url,
        description: description.clone(),
        language,
        stars,
        forks,
        watchers,
        issues,
        license,
        homepage,
        default_branch,
        archived,
        topics,
        created_at: created_at.clone(),
        updated_at: updated_at.clone(),
        pushed_at,
        html_url,
        release,
        recent_issues,
    };

    Ok(WebPage {
        title: full_name,
        author,
        cover_url,
        description,
        content_html,
        publish_time: updated_at.or(created_at),
        site_name: "GitHub".into(),
        github: Some(github),
    })
}

async fn fetch_github_extras(
    client: &Client,
    owner: &str,
    repo: &str,
    token: Option<&str>,
) -> (Option<GithubRelease>, Vec<GithubIssue>) {
    let (release, issues) = tokio::join!(
        fetch_github_latest_release(client, owner, repo, token),
        fetch_github_recent_issues(client, owner, repo, token),
    );
    (release, issues)
}

async fn fetch_github_latest_release(
    client: &Client,
    owner: &str,
    repo: &str,
    token: Option<&str>,
) -> Option<GithubRelease> {
    let mut request = client
        .get(format!(
            "https://api.github.com/repos/{owner}/{repo}/releases/latest"
        ))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = token.filter(|value| !value.trim().is_empty()) {
        request = request.bearer_auth(token.trim());
    }
    let response = request.send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let json: serde_json::Value = response.json().await.ok()?;
    let html_url = json["html_url"].as_str()?;
    let body = json["body"].as_str().map(|value| {
        let mut text = value.chars().take(600).collect::<String>();
        if value.chars().count() > 600 {
            text.push('…');
        }
        text
    });
    Some(GithubRelease {
        tag_name: json["tag_name"].as_str().unwrap_or("").to_string(),
        name: json["name"].as_str().map(String::from),
        html_url: html_url.to_string(),
        published_at: json["published_at"].as_str().map(String::from),
        body,
    })
}

async fn fetch_github_recent_issues(
    client: &Client,
    owner: &str,
    repo: &str,
    token: Option<&str>,
) -> Vec<GithubIssue> {
    let mut request = client
        .get(format!(
            "https://api.github.com/repos/{owner}/{repo}/issues"
        ))
        .query(&[
            ("state", "open"),
            ("sort", "updated"),
            ("direction", "desc"),
            ("per_page", "10"),
        ])
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = token.filter(|value| !value.trim().is_empty()) {
        request = request.bearer_auth(token.trim());
    }
    let Ok(response) = request.send().await else {
        return Vec::new();
    };
    if !response.status().is_success() {
        return Vec::new();
    }
    let Ok(items) = response.json::<Vec<serde_json::Value>>().await else {
        return Vec::new();
    };
    items
        .iter()
        .filter(|item| item["pull_request"].is_null())
        .take(5)
        .map(|item| GithubIssue {
            number: item["number"].as_i64().unwrap_or(0),
            title: item["title"].as_str().unwrap_or("").to_string(),
            state: item["state"].as_str().unwrap_or("open").to_string(),
            html_url: item["html_url"].as_str().unwrap_or("").to_string(),
            user: item["user"]["login"].as_str().map(String::from),
            created_at: item["created_at"].as_str().map(String::from),
            comments: item["comments"].as_i64().unwrap_or(0),
        })
        .collect()
}

async fn fetch_github_readme(
    client: &Client,
    owner: &str,
    repo: &str,
    token: Option<&str>,
) -> Result<String, String> {
    let url = format!("https://api.github.com/repos/{owner}/{repo}/readme");
    let mut readme_request = client
        .get(&url)
        .header("Accept", "application/vnd.github.html+json");
    if let Some(token) = token.filter(|value| !value.trim().is_empty()) {
        readme_request = readme_request.bearer_auth(token.trim());
    }
    let response = readme_request
        .send()
        .await
        .map_err(|e| format!("连接 GitHub README 失败：{e}"))?;

    if !response.status().is_success() {
        return Err(format!("GitHub README HTTP {}", response.status()));
    }

    let text = response.text().await.map_err(|e| e.to_string())?;
    if text.trim_start().starts_with('<') {
        let mut html = text;
        if html.len() > 500_000 {
            let mut end = 500_000;
            while end > 0 && !html.is_char_boundary(end) {
                end -= 1;
            }
            html.truncate(end);
        }
        return Ok(html);
    }

    // Some GitHub API versions return the markdown/JSON payload instead.
    let raw = client
        .get(&url)
        .header("Accept", "application/vnd.github.raw")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    Ok(format!("<pre>{}</pre>", escape_html(&raw)))
}

fn meta_content(doc: &Html, attr: &str, name: &str) -> Option<String> {
    let selector = Selector::parse(&format!("meta[{attr}='{name}']")).ok()?;
    doc.select(&selector)
        .next()
        .and_then(|element| element.value().attr("content"))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(String::from)
}

fn first_text(doc: &Html, selector: &str) -> Option<String> {
    let selector = Selector::parse(selector).ok()?;
    doc.select(&selector)
        .next()
        .map(|element| element.text().collect::<String>().trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn fetch_html_page(url: &str) -> Result<WebPage, String> {
    let client = Client::builder()
        .user_agent(WEB_USER_AGENT)
        .timeout(std::time::Duration::from_secs(25))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(url)
        .header("Accept", "text/html,application/xhtml+xml")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("网页请求失败 HTTP {}", resp.status()));
    }
    let html = resp.text().await.map_err(|e| e.to_string())?;
    let doc = Html::parse_document(&html);

    let title = meta_content(&doc, "property", "og:title")
        .or_else(|| meta_content(&doc, "name", "twitter:title"))
        .or_else(|| first_text(&doc, "title"))
        .unwrap_or_else(|| url.to_string());
    let description = meta_content(&doc, "property", "og:description")
        .or_else(|| meta_content(&doc, "name", "description"))
        .or_else(|| meta_content(&doc, "name", "twitter:description"));
    let cover_url = meta_content(&doc, "property", "og:image")
        .or_else(|| meta_content(&doc, "name", "twitter:image"));
    let author = meta_content(&doc, "name", "author")
        .or_else(|| meta_content(&doc, "property", "article:author"));
    let publish_time = meta_content(&doc, "property", "article:published_time").or_else(|| {
        let selector = Selector::parse("time[datetime]").ok()?;
        doc.select(&selector)
            .next()
            .and_then(|element| element.value().attr("datetime"))
            .map(String::from)
    });
    let site_name = meta_content(&doc, "property", "og:site_name")
        .or_else(|| url::Url::parse(url).ok().and_then(|u| u.host_str().map(String::from)))
        .unwrap_or_default();

    let mut content_html = String::new();
    for selector in [
        "article",
        "main",
        "[role='main']",
        ".article-content",
        ".post-content",
        ".markdown-body",
        "#content",
        ".content",
        "body",
    ] {
        let Ok(selector) = Selector::parse(selector) else {
            continue;
        };
        if let Some(element) = doc.select(&selector).next() {
            if element.text().collect::<String>().trim().len() >= 80 {
                content_html = element.html();
                break;
            }
        }
    }
    if content_html.is_empty() {
        content_html = description
            .as_ref()
            .map(|text| format!("<p>{}</p>", escape_html(text)))
            .unwrap_or_else(|| "<p>未能提取正文内容，请打开原网页查看。</p>".into());
    }
    if content_html.len() > 500_000 {
        let mut end = 500_000;
        while end > 0 && !content_html.is_char_boundary(end) {
            end -= 1;
        }
        content_html.truncate(end);
    }

    Ok(WebPage {
        title,
        author,
        cover_url,
        description,
        content_html,
        publish_time,
        site_name,
        github: None,
    })
}
