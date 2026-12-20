# CodeRabbit's open findings on one pull request. It puts them in three places: architecture findings and
# listed comments in the body of a review, and review threads. Each has a marker, and a marker that yields
# no finding is an error, so a change of format cannot hide one.

# Markup inside a code span or a code block stays.
def outside_code($markup; $with): gsub("(?<code>```[\\s\\S]*?```|``[^\\n]+?``|`[^`\\n]+`)|" + $markup; .code // $with);
def plain:
  outside_code("<[^>]*>"; " ") | gsub("&nbsp;"; " ") | gsub("&apos;|&#39;"; "'") | gsub("&quot;"; "\"")
  | gsub("&lt;"; "<") | gsub("&gt;"; ">") | gsub("&amp;"; "&") | gsub("\\s+"; " ") | sub("^ "; "") | sub(" $"; "");
def count($marker): [scan($marker)] | length;
def same($n; $what): if length == $n then . else error("\($n) \($what) markers, \(length) read") end;
# A word in bold, a badge such as `_🟠 Major_`, a badge's alt text, or a severity marker, whichever comes first.
def severity:
  "(critical|major|minor|trivial|nitpick|info)" as $word
  | [scan("(?:[*>\"]\\s*|severity:)" + $word + "\\b|_[^\\sA-Za-z0-9_]+\\s+" + $word + "_"; "i") | .[0] // .[1]][0] // "unknown" | ascii_downcase;
def before_prompt: split("<!-- ai-agent-prompt:start")[0] | split("<details>")[0];

def architecture:
  . as $review | .body
  | [scan("<!-- actionable-architecture-row:start -->([\\s\\S]*?)<!-- actionable-architecture-row:end -->")[0]]
  | same($review.body | count("<!-- actionable-architecture-row:start"); "architecture")
  | to_entries[]
  | {id: "a\($review.id)-\(.key + 1)", severity: (.value | severity), commit: $review.commit_id, where: "architecture", text: (.value | plain)};

# The badge is in the summary or the item before the title, and the severity is in the line that names the file.
# An item that CodeRabbit did not verify has no title, and starts with that line.
def listed:
  . as $review | .body
  | [scan("((?:<li><div>(?=<code>)|(?:<li><div>|<summary>)[^\\n]*?<strong>([^\\n]*?)</strong></(?:div|summary)>\\s*<div>)(<code>[^\\n]*)</div>)([\\s\\S]*?)<!-- cr-comment:v1:(\\w+)")]
  | same($review.body | count("<!-- cr-comment:v1:"); "comment")
  | .[]
  | {id: "c\(.[4][0:12])", severity: (.[0] | severity), commit: $review.commit_id,
     where: ([.[2] | scan("<code>([^<]*)</code>")[0] | plain] | join(":")), text: (((.[1] // "") + " " + (.[3] | before_prompt)) | plain)};

def thread:
  .comments.nodes[0] as $first
  | {id: "t\($first.databaseId)", severity: ($first.body | severity), commit: $first.originalCommit.oid,
     where: "\(.path):\(.line // .originalLine)",
     text: ($first.body | before_prompt | sub("^(<!--[^\\n]*-->\\n\\n)?[^\\n]*\\n\\n(?=\\s*\\S)"; "") | outside_code("\\*\\*"; "") | plain)};

def rank: {critical: 0, major: 1, unknown: 2, minor: 3}[.severity] // 4;

($done | split("\n")) as $done
| [$reviews[][] | select(.user.login == "coderabbitai[bot]" and .body != "")] as $bodies
| ($bodies[] | select(.body | test("## Review comments|actionable comment") and (test("<!-- (actionable-architecture-row|cr-comment:v1|actionable-inline):") | not))
   | error("review \(.id) has no marker")),
  ([$bodies[] | architecture, listed]
   + [$threads[].data.repository.pullRequest.reviewThreads.nodes[]
      | select((.isResolved | not) and .comments.nodes[0].author.login == "coderabbitai") | thread]
   | unique_by(.id) | map(select(.id as $id | $done | index($id) | not)) | sort_by(rank)
   | if length == 0 then "no open findings"
     else .[] | "\(.severity)\t\(.id)\t\(.commit[0:7])\t\(.where)\n    \(.text)\n" end)
