import conf_process
import api_client
import argparse
import sys

parser = argparse.ArgumentParser(description="")
parser.add_argument("--name", required=True)
arg = parser.parse_args()

def main(api_key, project_name):
    repo_url = conf_process.input(project_name)
    ai_result = api_client.client(api_key, repo_url)

    return ai_result

if __name__ == "__main__":
    print(main(
        sys.stdin.readline().strip(),
        arg.name
    ))
