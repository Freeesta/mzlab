"""Read-only projection of queue IDs onto open and recently merged PRs."""
from collections import defaultdict
from pathlib import Path

if __package__:
    from . import coda_drift, controlla_coda
else:
    import coda_drift
    import controlla_coda

ROOT = Path(__file__).resolve().parents[1]
MERGED = """
query($owner:String!, $name:String!) {
  repository(owner:$owner, name:$name) {
    pullRequests(last:100, states:MERGED, baseRefName:"main", orderBy:{field:UPDATED_AT,direction:ASC}) {
      nodes { number body }
    }
  }
}
"""


def queue(root=ROOT):
    data = {}
    for name in ("CODA.md", "CODA-2.md"):
        text = (root / "docs/coda" / name).read_text(encoding="utf-8")
        for _, (task, _, needs, _) in controlla_coda.rows(text):
            if task in data:
                raise ValueError(f"Duplicate queue task {task}")
            data[task] = needs
    return data


def links(prs):
    result = defaultdict(set)
    for pr in prs:
        info = coda_drift.parse(pr.get("body") or "")
        if info:
            for task in info["remove"]:
                result[task].add(pr["number"])
    return result


def view(tasks, opened, merged):
    # A PR can merge between the two API reads. Prefer its final body.
    merged = list(merged)
    numbers_merged = {pr["number"] for pr in merged}
    active = links(pr for pr in opened if pr["number"] not in numbers_merged)
    done = links(merged)
    for task, needs in tasks.items():
        numbers = sorted(active[task] | done[task])
        if len(active[task]) > 1 or (active[task] and done[task]):
            state = "overlap"
        elif done[task]:
            state = "verify removal"
        elif active[task]:
            state = "in PR" if needs == "-" else "check prerequisite"
        elif needs == "-":
            state = "candidate"
        elif any(done.get(dep.strip()) for dep in needs.split(",")):
            state = "review dependency"
            numbers = sorted({n for dep in needs.split(",") for n in done.get(dep.strip(), ())})
        else:
            state = "waiting"
        yield task, state, numbers


def summary(tasks, opened, merged):
    from collections import Counter
    items = list(view(tasks, opened, merged))
    counts = Counter(state for _, state, _ in items)
    yield ""
    yield "### Roadmap queue"
    yield " · ".join(f"{key} ({counts[key]})" for key in sorted(counts))
    yield ""
    yield "Uses explicit Queue removals on open PRs and the 100 most recently updated merges into main. Verify candidates and ownership before dispatch."
    for task, state, numbers in items:
        if state not in ("candidate", "waiting"):
            yield f"- `{task}` {state} " + " ".join(f"#{n}" for n in numbers)
