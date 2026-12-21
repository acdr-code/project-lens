from pathlib import Path

def input(project_name):
    config_path = Path(f"projects/{project_name}.conf")
    content = config_path.read_text(encoding="utf-8")
    lines = content.splitlines()
    github_repo = lines[1]

    return github_repo

def output(ai_analyze_result, project_name):
    with open(f"{project_name}_ai_result.tmp") as f:
        f.write(ai_analyze_result)
