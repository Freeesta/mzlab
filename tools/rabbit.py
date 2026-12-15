"""Read open CodeRabbit inline threads for one mzLab PR with authenticated gh."""
import argparse
import json
import re
import subprocess

QUERY = """
query($number:Int!, $endCursor:String) {
  repository(owner:"mzCommons", name:"mzlab") {
    pullRequest(number:$number) {
      reviewThreads(first:100, after:$endCursor) {
        pageInfo { hasNextPage endCursor }
        nodes {
          isResolved isOutdated path line
          comments(first:1) { nodes { author { login } body url } }
        }
      }
    }
  }
}
"""


def digest(thread):
    comments = thread["comments"]["nodes"]
    if thread["isResolved"] or not comments:
        return None
    root = comments[0]
    if (root["author"] or {}).get("login") != "coderabbitai":
        return None
    body = re.sub(r"<!--.*?-->|<[^>]+>", "", root["body"], flags=re.S).strip()
    severity = re.search(r"\b(Critical|Major|Minor|Trivial)\b", body[:100])
    if severity:
        body = body.partition("\n")[2].strip() or body
    title = " ".join(body.split("\n\n")[0].split()).strip("*")[:180]
    state = "outdated " if thread["isOutdated"] else ""
    level = severity[0] if severity else "Review"
    return f"{state}{level} {thread['path']}:{thread['line'] or '-'} {title} {root['url']}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pr", type=int)
    args = parser.parse_args()
    command = ["gh", "api", "graphql", "--paginate", "--jq", ".data.repository.pullRequest.reviewThreads.nodes[] | @json",
               "-f", "query=" + QUERY, "-F", f"number={args.pr}"]
    lines = subprocess.check_output(command).splitlines()
    rows = []
    for line in lines:
        if row := digest(json.loads(line)):
            rows.append(row)
    print(f"#{args.pr} open CodeRabbit inline threads: {len(rows)}", *rows, sep="\n")


if __name__ == "__main__":
    main()
