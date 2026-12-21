import httpx
import base64

def github_client(repo_link):
    items = repo_link.split('/')

    if items[0] != 'https:' or items[1] != '' or items[2] != 'github.com':
        return "Github link invalid"

    owner = items[3]
    repo = items[4]

    readme_url = f"https://api.github.com/repos/{owner}/{repo}/readme"

    try:
        readme_response = httpx.get(url=readme_url, timeout=30)
    except Exception:
            return "Can't send request to github API right now"

    readme_response.raise_for_status()
    readme_data = readme_response.json()
    readme_content = base64.b64decode(readme_data["content"]).decode("utf-8")

    return readme_content
