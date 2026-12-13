"""Read-only projection of queue IDs onto open and recently merged PRs."""
from collections import Counter, defaultdict

if __package__:
    from . import coda_drift, queue_issues
else:
    import coda_drift
    import queue_issues

MERGED = """
query($owner:String!, $name:String!) {
  repository(owner:$owner, name:$name) {
    pullRequests(last:100, states:MERGED, baseRefName:"main", orderBy:{field:UPDATED_AT,direction:ASC}) {
      nodes { number body }
    }
  }
}
"""


def queue(fetch):
    return queue_issues.backlog(queue_issues.load(fetch))


def links(tasks, prs):
    result = defaultdict(set)
    for pr in prs:
        info = coda_drift.parse(pr.get("body") or "")
        if info:
            for task in coda_drift.linked(info, tasks):
                result[task].add(pr["number"])
    return result


def view(tasks, opened, merged):
    # A PR can merge between the two API reads. Prefer its final body.
    merged = list(merged)
    numbers_merged = {pr["number"] for pr in merged}
    active = links(tasks, (pr for pr in opened if pr["number"] not in numbers_merged))
    done = links(tasks, merged)
    for task in tasks.active:
        numbers = sorted(active[task] | done[task])
        if len(active[task]) > 1 or (active[task] and done[task]):
            state = "overlap"
        elif done[task]:
            state = "verify completion"
        elif active[task]:
            state = "check prerequisite" if task in tasks.waiting else "in PR"
        elif completed := {n for dep in tasks.dependencies.get(task, ()) for n in done.get(dep, ())}:
            numbers = sorted(completed)
            state = "review dependency"
        else:
            state = "waiting" if task in tasks.waiting else "unlinked"
        yield task, state, numbers


def summary(tasks, opened, merged):
    items = list(view(tasks, opened, merged))
    counts = Counter(state for _, state, _ in items)
    yield ""
    yield "### GitHub queue"
    yield " · ".join(f"{key} ({counts[key]})" for key in sorted(counts)) or "No open queue tasks."
    yield ""
    yield "Links use Queue IDs, single-issue references and legacy removals on open PRs and the 100 most recently updated merges into main. Verify dependencies and ownership in Issues."
    for note in tasks.warnings:
        yield f"- {note}"
    for task, state, numbers in items:
        if numbers:
            yield f"- `{task}` (issue #{tasks.active[task]}) {state} " + " ".join(f"#{n}" for n in numbers)
