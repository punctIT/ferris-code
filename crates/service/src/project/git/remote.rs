use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Site {
    GitHub,
    GitLab,
    Bitbucket,
    Forgejo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    site: Site,
    host: String,
    path: String,
}

impl Remote {
    pub fn read(address: &str) -> Option<Self> {
        let (host, path) = parts(address)?;
        let site = match host.as_str() {
            "bitbucket.org" => Site::Bitbucket,
            "codeberg.org" => Site::Forgejo,
            host if host == "github.com" || host.starts_with("github.") => Site::GitHub,
            host if host == "gitlab.com" || host.starts_with("gitlab.") => Site::GitLab,
            _ => return None,
        };
        let path = path.trim_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path).to_owned();
        (path.split('/').filter(|part| !part.is_empty()).count() >= 2).then_some(Self {
            site,
            host,
            path,
        })
    }

    pub fn new_pull_request(&self, branch: &str, into: &str) -> Option<String> {
        let mut page = Url::parse(&format!("https://{}", self.host)).ok()?;
        let steps = self.path.split('/');
        let compared = format!("{into}...{branch}");
        {
            let mut path = page.path_segments_mut().ok()?;
            path.pop_if_empty().extend(steps);
            match self.site {
                Site::GitHub => path.push("compare").extend(branch.split('/')),
                Site::GitLab => path.extend(["-", "merge_requests", "new"]),
                Site::Bitbucket => path.extend(["pull-requests", "new"]),
                Site::Forgejo => path.push("compare").extend(compared.split('/')),
            };
        }
        match self.site {
            Site::GitHub => page.set_query(Some("expand=1")),
            Site::GitLab => {
                let name = "merge_request[source_branch]";
                page.query_pairs_mut().append_pair(name, branch);
            }
            Site::Bitbucket => {
                page.query_pairs_mut().append_pair("source", branch);
            }
            Site::Forgejo => {}
        }
        Some(page.into())
    }
}

fn parts(address: &str) -> Option<(String, String)> {
    if address.contains("://") {
        let url = Url::parse(address).ok()?;
        let known = matches!(url.scheme(), "https" | "http" | "ssh" | "git");
        let host = url.host_str().filter(|_| known)?;
        return Some((host.to_lowercase(), url.path().to_owned()));
    }
    let (place, path) = address.split_once(':')?;
    let host = place.rsplit('@').next()?;
    let is_drive = host.len() < 2 || path.starts_with('\\');
    (!is_drive && !host.contains(['/', '\\'])).then(|| (host.to_lowercase(), path.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_known_site_gets_its_page() {
        let page = |address: &str| {
            Remote::read(address).and_then(|remote| remote.new_pull_request("fix/#1 a", "main"))
        };
        let github = "https://github.com/ada/app/compare/fix/%231%20a?expand=1";
        for address in [
            "https://github.com/ada/app.git",
            "https://token@github.com/ada/app",
            "git@github.com:ada/app.git",
            "ssh://git@github.com:22/ada/app.git/",
        ] {
            assert_eq!(page(address).as_deref(), Some(github), "{address}");
        }
        let gitlab = page("git@gitlab.com:team/part/app.git").unwrap();
        assert!(gitlab.starts_with("https://gitlab.com/team/part/app/-/merge_requests/new?"));
        assert!(gitlab.ends_with("=fix%2F%231+a"));
        let bitbucket = page("https://bitbucket.org/ada/app.git").unwrap();
        assert!(bitbucket.contains("/ada/app/pull-requests/new?source="));
        let codeberg = page("https://codeberg.org/ada/app.git").unwrap();
        assert!(codeberg.ends_with("/ada/app/compare/main...fix/%231%20a"));
    }

    #[test]
    fn other_places_have_no_page() {
        for address in [
            "C:\\work\\app",
            "../app.git",
            "/srv/git/app.git",
            "https://example.com/ada/app.git",
            "file:///srv/github.com/ada/app",
            "git@github.com:app",
        ] {
            assert_eq!(Remote::read(address), None, "{address}");
        }
    }
}
