import httpx
from github_client import github_client

API_URL = "https://openrouter.ai/api/v1/chat/completions"

def client(api_key, repo_link):
    headers = {
        "Authorization": f"Bearer {api_key}",
        "Content-Type": "application/json"
    }

    payload = {
        "model": "openrouter/free",
        "messages": [
            {"role": "user", "content": f"Hello! I want you to give me a good summery in exactly 15 lines about this repo {repo_link}, if you can't access it here is the readme {github_client(repo_link)}, and just use simple text. don't make any table, code boxes and ect, just simple text about this repo whould help, and please just and just say about the repo, nothing else"}
        ]
    }

    response = httpx.post(
        API_URL,
        headers=headers,
        json=payload,
        timeout=60
    )

    data = response.json()
    result = data["choices"][0]["message"]["content"]

    return result
