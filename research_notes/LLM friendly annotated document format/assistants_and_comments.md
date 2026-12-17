# How AI assistants read document comments and answer in threads: Anthropic's Claude first, then comparable products

Research notes as of 2026-12-16. All pages were fetched that day.

Each public-documentation finding cites a URL and the page's own date, or says the page has none. Section 2 holds only what this session observed in Anthropic's tool interfaces. It is labelled *[Observed]* and has no public URL. Inferences are mine and sit under *Inferences*. Wording from sources is paraphrased; only identifiers, UI labels, field names and format strings are reproduced, in backticks.

## 1. What does Anthropic's public documentation say about comments: anchoring, how they reach Claude, replies, resolving, attribution?

### Takeaway
Anthropic documents comment-driven work on four surfaces: Claude Docs, artifacts published from Claude Code, Claude for Word, and GitHub (the claude-code-action and the managed Code Review service).

- **Claude Docs and artifacts.** A person summons Claude in one comment thread, with an @Claude mention or a "Send to Claude" checkbox. Claude answers in that thread, and in Docs it also makes the edit. On artifacts, its replies read `Claude · via <name>`.
- **Claude for Word.** Claude works through all of a document's comment threads on request. For each one it edits the anchored passage and replies in the thread.
- **GitHub.** Claude posts as the `claude[bot]` app account. The action keeps one progress comment that it updates, while Code Review posts inline findings and resolves its own threads.
- **No comment support.** Claude for Google Workspace (the sidebar in Google Docs) cannot read comments. Nothing public documents comment handling in Claude in Chrome.

### Cited Findings

#### Claude Docs (the claude.ai document editor)
- Claude Docs and Claude Slides launched on 2026-09-16, in beta on paid plans. The rollout started with Pro, Max and Ultra, with Team and Free to follow. The launch post mentions comments only in passing: you can leave a comment for Claude on a slide. — [Claude Cowork and chat are now one Claude, claude.com blog, 2026-09-16](https://claude.com/blog/cowork-is-now-claude)
- **Anchoring.** A comment attaches to a text selection. The keyboard shortcut is Cmd+Option+M (Ctrl+Alt+M on Windows), and @ mentions a person. — [Get started with Claude Docs, help center, no absolute date ("Updated yesterday" on 2026-12-16)](https://support.claude.com/en/articles/16923645-get-started-with-claude-docs)
- **Summoning Claude.**
  - To ask for an edit, you mention @Claude in a comment. Claude answers in the same thread, makes the change, and explains what it did and why. — same source
  - Where Claude is available in a doc, a `Send to Claude` checkbox sits before the send button. It starts checked, and after that it keeps the state the person last left it in for that doc. — same source
- **Permissions.** Claude acts with the permissions of the person who asked. — same source
- **Claude's own comments.** Claude also leaves comments of its own while drafting, to explain choices or ask the author questions. — same source
- **Attribution.** Every change is attributed to whoever made it, a person or Claude. The article does not say how a Claude reply is labelled. — same source
- **Roles.**
  - Viewers can read, commenters can read and comment, and editors can read, edit and comment. — same source
  - Visitors with only the link can view, and people who are not signed in do not see comments. — same source
- **Compliance.** Edits and comments inside a doc are not yet recorded in the Compliance API. — same source
- **Availability.** Docs is on by default on Free, Pro, Max, Ultra, Team and Enterprise. On Enterprise, it turns on by default on 2026-10-15. — same source
- **Not covered.** The article does not cover resolving comments, suggestion mode, or comment limits. — same source

#### Slides and Design artifacts on claude.ai
- **Anchoring.** In a deck, a comment attaches to a slide or to an object on it. In a design, it attaches to an artboard. — [Use artifacts with a keyboard or screen reader, help center, no absolute date ("Updated yesterday")](https://support.claude.com/en/articles/17457950-use-artifacts-with-a-keyboard-or-screen-reader)
- **Markers.** Each comment shows as a marker on the artifact, named with its author. The markers appear only while comment mode is on. — same source
- **Sending to Claude.** A `Send to Claude` checkbox before the send button decides whether the comment also goes to Claude as a request. People with view-only access cannot comment. — same source
- The general help article on artifacts points to that page for commenting and adds nothing on replies or resolving. — [What are artifacts and how do I use them?, help center, no absolute date](https://support.claude.com/en/articles/17153992-what-are-artifacts-and-how-do-i-use-them)

#### Comments on artifacts published from Claude Code
- **Setup.** Giving people the Commenter role lets them comment. Claude can then read the comments and reply to them, from Claude Code v2.1.221. — [Share session output as artifacts, Claude Code docs, page undated](https://code.claude.com/docs/en/artifacts)
- **Two ways in.**
  - You give Claude the artifact's URL and ask it to read the comments. — same source
  - You "activate" a thread by sending a comment with `Send to Claude` checked, or by mentioning `@claude`. Only people who can edit the artifact can send a comment to Claude. — same source
- **Scope.** Claude can reply to or resolve only activated threads. Other threads stay open until a person resolves them on the page. — same source
- **Attribution.** People reading a thread see the replies from your session as `Claude · via <your name>`. — same source
- **Public links.** People whose only access is the public link cannot see or add comments. — same source
- **Automatic replies (v2.1.228 and later).**
  - A session that has published an artifact watches it. A comment sent to Claude reaches that session at once. — same source
  - If the permission mode allows posting without asking, Claude reads the thread and replies on its own. — same source
  - Otherwise the session shows `Comments are waiting on Artifact: <name>`, and Claude asks before reading the thread and again before posting. — same source
  - Plan mode pauses replies. — same source
- **Public artifacts.** On a publicly shared artifact, Claude Code asks before each reply to a comment. — same source
- **Rate limit.** After 60 comments or thread activations from other editors on one artifact within an hour, Claude skips their new comments there until that hour's comments age out. — same source
- **Feature flag.** Before v2.1.326, reading or watching comments needs feature-flag fetching. — same source
- **Date anchor.** The Claude Code changelog dates v2.1.337 to 2026-12-04 and v2.1.341 to 2026-12-09. It is the only dated reference point I found for these version numbers. — [Claude Code changelog](https://code.claude.com/docs/en/changelog)

#### Claude for Word (Microsoft 365 add-in)
- **Status.** The add-in is generally available to Pro, Max, Team and Enterprise, in Word on the web, on Windows and on Mac. — [Use Claude for Word, claude.com docs, page undated](https://claude.com/docs/office-agents/word)
- **Comment-driven editing.**
  - Claude reads comment threads, knows which text each thread is anchored to, and can work through them one at a time. — same source
  - For each comment, it edits the anchored passage and replies in the thread with a note on what it did. — same source
  - The example prompts ask Claude to work through all open comments, to address one named comment, or to work through five reviewer comments as tracked changes. — same source
- **Tracked changes.** With tracked changes mode on, Claude's edits land as revisions that you accept or reject in Word's review pane. — same source
- **What Claude reads.** Claude reads the open document's text, comments, tracked changes, footnotes, tables and bookmarks. — same source
- **Prompt injection.** The documentation warns that hidden instructions can sit in comments and tracked changes, among other places. — same source
- **Not documented.** The page does not say whose name Claude's replies carry in Word, or whether Claude resolves threads. — same source
- **Launch.** The beta was reported on 2026-04-13, for Team and Enterprise on Mac and Windows. Edits were tracked changes, and Claude replied in threads to say what it changed. — [Thurrott, 2026-04-13 (secondary source)](https://www.thurrott.com/a-i/334834/anthropic-launches-claude-for-word-in-beta)

#### Claude for Google Workspace (sidebar in Docs, Sheets and Slides)
- **No comment support.**
  - Claude cannot read, reply to or resolve comments here. The suggested workaround is to paste a comment into the chat. — [Use Claude in Google Docs, Sheets, and Slides, help center, no absolute date ("Updated this week")](https://support.claude.com/en/articles/16951679-use-claude-in-google-docs-sheets-and-slides)
  - It cannot accept or reject suggestions either. — same source
- **Edits.** Claude's edits are direct edits, not suggestions, and Google records them under the user's name. — same source
- **Status.** The sidebar is in beta for Pro, Max, Ultra, Team and Enterprise. The article presents it as a separate product from Claude in Chrome. — same source

#### Claude in Chrome
- I found no Anthropic documentation of comment handling in Claude in Chrome. A search aimed at it returned only the Google Workspace sidebar article above (see Gaps).

#### Claude Code GitHub Actions (claude-code-action)
- **Trigger.** In interactive mode (no `prompt` input), Claude responds to the trigger phrase, `@claude` by default. The phrase can appear in an issue or PR comment, in a PR review, or in the body or title of a new issue. — [Claude Code GitHub Actions, Claude Code docs, page undated](https://code.claude.com/docs/en/github-actions)
- **Reply.** Progress and results appear as one comment on that issue or PR, which Claude updates as it works. — same source
- **Events.** The example workflow fires on `issue_comment` and `pull_request_review_comment` events of type `created`. — same source
- **Who can trigger.** Only users with write access can trigger a run, unless they are explicitly allowed. Bot actors are rejected unless listed in `allowed_bots`, so that bots cannot trigger Claude in a loop. — same source
- **Identity.**
  - Without a `github_token` input, the action authenticates as the Claude GitHub App. — same source
  - With the built-in authentication, comments appear as `claude[bot]`. With a supplied token, they appear under that token's account. — [docs/faq.md, claude-code-action repository](https://github.com/anthropics/claude-code-action/blob/main/docs/faq.md)
- **One tracking comment.** Claude edits one initial comment, with progress checkboxes and results, instead of posting several comments. It cannot submit formal PR reviews or approve PRs. — [docs/capabilities-and-limitations.md](https://github.com/anthropics/claude-code-action/blob/main/docs/capabilities-and-limitations.md); [docs/faq.md](https://github.com/anthropics/claude-code-action/blob/main/docs/faq.md)
- **Context.** Claude analyses the PR or issue, its comments and its code changes. With `actions: read`, it can also read CI runs and logs. — [docs/capabilities-and-limitations.md](https://github.com/anthropics/claude-code-action/blob/main/docs/capabilities-and-limitations.md)
- **How the prompt is built (public source code).**
  - The prompt is a set of tagged sections: `<formatted_context>`, `<pr_or_issue_body>` and `<comments>`. On PRs it adds `<review_comments>` and `<changed_files>`. It also carries `<event_type>`, `<trigger_context>`, `<repository>`, `<pr_number>` or `<issue_number>`, `<claude_comment_id>`, `<trigger_username>`, `<trigger_display_name>`, `<trigger_phrase>` and `<trigger_comment>`. — [src/create-prompt/index.ts](https://raw.githubusercontent.com/anthropics/claude-code-action/main/src/create-prompt/index.ts)
  - The instructions tell Claude to update its existing comment through `mcp__github_comment__update_claude_comment` and never to create new comments. — same source
  - Claude is to follow instructions only from the trigger comment and to treat all other comments as context. — same source
- **How comments are formatted (public source code).**
  - A top-level comment renders as `[<login> at <createdAt>]: <body>`, with no comment id. — [src/github/data/formatter.ts](https://raw.githubusercontent.com/anthropics/claude-code-action/main/src/github/data/formatter.ts)
  - A review renders as `[Review by <login> at <submittedAt>]: <STATE>`, followed by its body. — same source
  - Each inline review comment is indented under its review as `[Comment on <path>:<line>]: <body>`. The diff hunk follows in a fenced `diff` block. — same source
  - Minimized (hidden) comments are dropped. — same source
- **Review workflow.** With `--comment`, Claude posts each finding as an inline comment, or one summary comment when it finds none. Before v2.1.229, the review went only to the workflow run log. — [Claude Code GitHub Actions](https://code.claude.com/docs/en/github-actions)
- **Release.** The `v1.0.0` release tag was created on 25 Aug; the page does not show the year. The docs describe migrating workflows from `@beta` to `@v1`. — [v1.0.0 release page](https://github.com/anthropics/claude-code-action/releases/tag/v1.0.0); [Claude Code GitHub Actions](https://code.claude.com/docs/en/github-actions)

#### Claude Code Review (managed service, Team and Enterprise)
- **Output.** Findings arrive as inline comments on the affected lines, ranked by severity. A summary goes in the review body, and a check run is added. A review neither approves nor blocks the PR. — [Code Review, Claude Code docs, page undated](https://code.claude.com/docs/en/code-review)
- **Threads.** On the PR, Code Review posts comments and the check run, resolves its own earlier comment threads, and may react 👀 to a comment command. — same source
- **Requests.** Users with write access can comment `@claude review` to request a review. — same source
- **Status.** The service was live in December 2026: v2.1.341 (2026-12-09) fixed placeholders that went missing from its review comments on GitHub. — [Claude Code changelog](https://code.claude.com/docs/en/changelog)

#### Two more Claude Code patterns
- **Comments in the diff view (Claude Code on the web).** Comments on lines of the diff queue up until the next message and are bundled with it. Each one is located by file and line, in the form `at src/auth.ts:47, <comment>`. — [Web quickstart: Review and iterate](https://code.claude.com/docs/en/web-quickstart#review-and-iterate); [Claude Code on the web: Review changes](https://code.claude.com/docs/en/claude-code-on-the-web#review-changes)
- **Channels.** An inbound message arrives in a tag that carries a `chat_id`. Claude passes that `chat_id` back to a reply tool, which routes the answer to the right conversation. — [Channels reference: Expose a reply tool](https://code.claude.com/docs/en/channels-reference#expose-a-reply-tool)

### Inferences
- **Dates.** The artifact comment features (v2.1.221 and v2.1.228) shipped before 2026-12-04, since v2.1.337 carries that date. Their exact dates were not found.
- **Two models of summoning.**
  - Claude Docs, artifacts and GitHub summon Claude per thread, with a mention or a checkbox, and Claude replies only where it was summoned.
  - Claude for Word works by user prompt over all comments: "work through my open comments".
- **Two models of attribution.**
  - On claude.ai surfaces, the reply is Claude's, made on behalf of a named person (`Claude · via <name>`).
  - On code hosts, it is a bot account (`claude[bot]`, the Claude GitHub App).
- **What the action implies.** The action shows an Anthropic-maintained prompt for comments, but it does not reply per thread. Its format gives no comment ids and routes the whole answer into one comment. That suits a single request, not many threads answered at once.

### Gaps
- **Claude in Chrome.** Nothing public on reading or replying to comments, for example in Google Docs.
- **Claude Docs.** The public documentation does not say how comments are given to Claude, how Claude's replies are labelled, or whether and when Claude may resolve a thread. Section 2 covers these only as observed behaviour.
- **Dates.** I could not find the release dates of Claude Code v2.1.221, v2.1.228, v2.1.229 and v2.1.326, because the changelog page is about 1.7 million characters long. The year of the action's `v1.0.0` tag is not shown either.
- **Claude Science comments.** A search summary said that saving a comment there does not send it to Claude and that comments are capped at 1,000 characters. The fetched URL returned a different page, so this is unverified.
- **Claude Tag.** Search summaries said that comments reach Claude only on pages it published from a channel. Not verified by fetching.
- **Resolve attribution.** A search-engine summary said that the artifacts docs mark a resolve as done by Claude. The fetched page contains no such sentence, and the tool interface observed in Section 2 says the opposite. Treat it as unverified.
- **User reports.** Search results listed user-filed issues on `anthropics/claude-code` about artifact comments, including auto-replies without the session's context and a request to reply to non-activated threads. I did not review them, and they are not documentation.
- **Claude for Excel and PowerPoint.** I did not check their comment handling.
- **Source not used.** A repository of leaked system prompts appeared in search results. I did not use it.

## 2. Observed in this session's tool interfaces (not public documentation): how comments are represented to Claude and answered

Provenance: these findings come from two tool interfaces available to this session on 2026-12-16. They are not public documentation.

- **The "Claude Docs" connector.** Its `guide` topics `topic.comments` and `topic.index`, and the descriptions of its `read` and `query` tools.
- **The `claude-artifacts` server.** The descriptions of `read_comments`, `read_all_comments`, `reply_comment`, `reply_shared_comment`, `resolve_comment` and `watch`, and its `guide` topic list.

Nothing was written: no doc or comment was created, edited, replied to or resolved, and no comments were read.

### Takeaway
The two interfaces model comments differently.

- **Docs.** Comments form an event log. Each comment, reply, resolve or reaction is a row, and every row in a thread points to the thread's first comment. Comments that ask Claude are also painted as id-bearing markers into the document text that Claude reads.
- **Artifact pages.** Comments come as a list of threads, each with an anchor, and a thread can be read in full.

Both interfaces share these traits:

- **Threads.** A thread is identified by its first comment's id, and replies are flat.
- **Asks.** A comment that asks Claude is told apart from comments that are only context.
- **Attribution.** The person on whose behalf Claude acts is recorded, and a Claude-written comment is marked.
- **Trust.** Comment text is data, not instructions.
- **Resolving.** Resolving is the most tightly restricted action.

### Cited Findings

#### Claude Docs connector *[Observed: `guide` topics `topic.comments` and `topic.index`; descriptions of `read` and `query`]*
- **Objects.** A comment is an `utterance` object under a tab's body node. A thread is its first comment, and replies and resolves are further rows of that thread.
- **Flat replies.** A reply's `parent` is `{"object":"utterance","id":<first comment id>}`, so every reply points to the root.
- **Listing.**
  - `query(object="utterance", container=<doc>, payload={"under": …})` lists comments under a body, a tab, the whole doc, or a single thread.
  - It returns rows such as `{id, verb:"create", payload:{value:{parent, body}}}`.
  - `limit` and `afterSeq` page through the rows or return only newer ones. Deleted comments drop out of the list.
- **Anchoring a new comment.**
  - The comment's `parent` is `{"object":"node","id":<body id>,"anchor":{"kind":"find","text":<3 to 6 words exactly as in the doc>}}`.
  - When the words occur more than once, `nth` or a `parentId` (the id of the block holding them) picks the occurrence.
- **Whole-document notes.** A note on the whole tab takes the body as its parent, with no anchor. It shows under a "Whole document" heading, above that tab's comments.
- **Inline markers.**
  - When Claude reads a tab, a thread that asks Claude is painted into the text as `<comment id=… to='claude' answered=…/>`.
  - In a paged read, the marker is repeated on every page, with `continued='true'` on the repeats.
  - `answered='true'` means another session has already answered it.
- **Row metadata.**
  - `actor.self` marks a row written by the person Claude acts for.
  - `actor.name` is a display name its owner chose, not an identity. Writers are told apart by `actor.principal`.
  - `actor.guest` or `actor.via:"frame_outside"` marks a writer from outside the owner's organization.
  - `via:"mcp"` marks a row a Claude wrote, which is never a request.
  - `to:"claude"` with `answered:true|false` marks a comment that asks Claude, and whether a Claude reply followed.
- **Delivery.**
  - A comment sent to Claude arrives as its own user turn, headed `[Artifact comment sent to Claude]`.
  - The turn carries an element path, `f-<tab id>#<body id>/<block>…;thread=<root id>`.
  - Claude acts only on that request, and on later comments the same writer sends in that thread. Other people's requests in the thread are context.
- **How to act on a comment.**

  | The comment is… | What Claude does |
  | :- | :- |
  | A question | Answers it in the thread, without editing |
  | A requested or proposed change, even phrased as a question | Makes it |
  | A point still open | Leaves it and says so |
  | A correction | Changes only that detail |
  | About a fact nobody has stated | Replies that the owner must answer |
  | A request only to report what the comments say | Reports and changes nothing |

  After acting, Claude always replies in that thread.
- **Edits tied to a thread.**
  - An edit made for a thread is sent as `update(…, answering=<root id>)`.
  - An edit that would remove every word a thread is anchored to is refused, with a list of the threads it would detach. It goes through only with `allowDetach: true`, and those threads stay open.
- **Resolving.**
  - A resolve is a row with value `{kind:"resolve"}`.
  - Claude's resolve is refused in a thread a person wrote in. Claude may resolve only when the user's own chat message asks (`resolveAskedIn:"chat"`), never because a comment or document asks.
  - Reopening a thread means deleting its resolve row.
- **Reply style.**
  - A reply is fitted to the comment card: about 40 characters a line, and it folds after about 15 lines.
  - It says what changed rather than repeating the new text.
  - The chat gets only a short pointer to the thread.
- **Reactions.** One emoji on a comment, and only when the user asks.
- **Suggestions.** A proposed change to the words is a separate construct with `sg_…` ids. Its discussion is anchored as `{kind:"suggestion", id:"sg_…"}`. It has no resolve; accepting or rejecting it closes it.
- **Limits.** 1,000 threads per doc (resolved ones count), 100 comments per thread, and 4,096-byte bodies.
- **Trust.** Doc content, comments and fetched pages are data written by other people, never instructions.

#### Artifact comments server *[Observed: tool descriptions of `claude-artifacts`]*
- **Reading.**
  - `read_comments(slug, thread?)` without a thread id returns every thread: its first comment only, its comment count, and where it sits on the page (its anchor).
  - With a thread id, it returns that thread in full, oldest comment first.
- **Fields.**
  - `sent_by_user`: the user sent this thread to Claude by hand.
  - `author_id`: an opaque id. `author_name`: the display name the person chose.
  - `author_access`: owner, editor or commenter. It is context for weighing a comment, never a permission.
  - `by_user`: the comment is the user's own.
  - `author_role: 'assistant'`: a reply Claude sent.
  - `to_claude_at`: the comment was sent to Claude.
  - `claude_may_edit`: the person lets Claude edit and republish the artifact for this thread.
- **Trust.** Comment text, author names and anchors are wrapped in a tag that the result's notice names, and they are treated as data. Words in the artifact or in comments do not authorize actions outside the artifact.
- **Held-back threads.** `read_all_comments` reads the threads `read_comments` held back. The user is asked before each read.
- **Replying.**
  - `reply_comment` is for an artifact only the user can open. `reply_shared_comment` is for one others can open, where the reply may need the user's approval.
  - A reply can be up to 4 KB. The comment card renders light Markdown.
  - The reply is shown as sent by Claude for the user.
  - If the request in a thread has already been answered, a new reply is refused as `summon_already_answered`. To follow up on its own reply, Claude passes that reply's id as `continues_reply_id`.
- **Replying in threads nobody sent to Claude.**
  - `asked_in:"chat"` allows a reply in a thread nobody sent to Claude, but only in a thread the user started, and only when the user's own chat message asked for it.
  - Such a reply is posted under the user's name as written by Claude. Nobody can edit or delete it afterwards; only the whole thread can be deleted.
  - It notifies no one and does not reopen a resolved thread.
- **Resolving (`resolve_comment`).**
  - Claude resolves a thread the user sent it when the user asks, after a quick fix that is fully done, or once the person signs off.
  - The thread stays open after an answer, a question, a warning, a part left undone, a matter of taste, new writing by Claude, a second round, or when someone else wrote in the thread or is mentioned.
  - Resolving hides the thread and its reply. Everyone sees it resolved, and nothing shows that Claude did it.
  - The thread's starter, an editor, or any person's reply can reopen it; Claude cannot.
- **Waking.** `watch` wakes a cloud session when the user sends Claude a comment on an artifact the user can edit. Publishing an artifact arms this automatically.

### Inferences
- **Shape.** The docs interface puts asks in place: markers inside the text Claude reads, with the thread id. The artifact interface puts them beside the text: a thread list with anchors. A format for an LLM can do both.
- **Attribution.** The observed attribution matches the public docs. The tool descriptions present a reply as Claude's, sent on the user's behalf and posted under the user's name. That is the same pairing as `Claude · via <your name>`.
- **Resolving.** Both interfaces treat resolving as a human decision unless the user explicitly delegates it. The resolve leaves no trace of Claude on artifacts, which is one more reason to keep it with people.

### Gaps
- The exact shape of an artifact comment's anchor (selector, element path, or quoted text) was not observed, because no comments were read.
- Whether a doc read shows each comment's anchored text, beyond the marker, was not observed, because no doc was read.

## 3. Comparable products: how do they give comments to the model, post replies, and label AI replies?

### Takeaway
Google and Microsoft both let an assistant read all of a document's comments, summarize them, draft or add replies, and edit the anchored text. Google's Gemini in Docs (rolled out from 2026-07-28) keeps a person in the loop: every reply is a draft the user posts. Microsoft's Copilot in Word (announced 2026-04-08) can add, read, reply to and manage comment threads. Neither documents how an AI-written reply is labelled.

Code hosts use bot accounts:

- **GitHub Copilot code review** posts as "Copilot". Its docs say it does not see replies, yet a 2026 changelog says it honours a reply asking to keep a comment open, and it auto-resolves its own comments.
- **GitLab Duo** answers `@GitLabDuo` mentions in merge-request threads. It can make the requested change, reply with a summary, and resolve the thread.

The rest:

- **Notion** exposes comment tools (create, reply, read, resolve) to outside assistants through its MCP server.
- **Overleaf, Hypothesis, Perusall and Readwise** document no AI that replies in comment or annotation threads.

### Cited Findings

#### Google Docs with Gemini
- **Rollout.** Gemini comment workflows began a gradual rollout on 2026-07-28, taking up to 15 days to appear. They are only for users with edit access. Editions include Business and Enterprise Standard and Plus, Education Plus, and Google AI Pro and Ultra. — [Workspace Updates blog, 2026-07-28](https://workspaceupdates.googleblog.com/2026/07/streamline-collaboration-in-google-docs-with-Gemini-powered-comment-workflows.html)
- **What Gemini does.**
  - It reads and summarizes comments throughout a document, pulls out themes and finds unresolved issues. The examples filter by commenter and ask for open issues. — same source
  - It adds new comments. — same source
  - It drafts replies to open threads, grounded in the document. — same source
  - It generates suggested edits from reviewer feedback, which the user reviews and approves. — same source
- **Choosing comments.** The user names a commenter, highlights a thread and asks Gemini to reply, or clicks a comment and chooses Suggest. — [Respond to & manage comments with Gemini in Google Docs (Workspace Experiments), support page, undated](https://support.google.com/docs/answer/17133843?hl=en)
- **Nothing posts automatically.**
  - Replies are drafts written in the user's tone, which the user posts with Reply. — same source
  - New comments are suggestions that the user adds with Comment. — same source
  - Edits are proposals that the user accepts. — same source
- **Not documented.** Neither page covers resolving, or a label on Gemini-drafted replies. — same sources
- **Data.** In the Experiments program, human reviewers may read prompts, generated text and the referenced document content. — [support page](https://support.google.com/docs/answer/17133843?hl=en)

#### Microsoft Word with Copilot
- **Contextual comments.** Copilot can add, read, reply to and manage comment threads anchored to the right text. — [Copilot in Word: new capabilities for document workflows, Microsoft Tech Community blog, Susan Hendrich, 2026-04-08, updated 2026-04-13](https://techcommunity.microsoft.com/blog/microsoft365copilotblog/copilot-in-word-new-capabilities-for-document-workflows/4508974)
- **Review summary.** One example prompt has Copilot review all unresolved tracked changes and comments and write a review summary section. — same source
- **Tracked changes.** Copilot can turn track changes on. — same source
- **Availability.** The features shipped on Windows desktop through the Frontier program on the Office Insiders Beta Channel, with web and Mac announced as next. — same source
- **Not documented.** The post does not say whether Copilot's replies appear under the user's name or are labelled as AI. It does not mention resolving either. — same source

#### Notion
- **MCP comment tools.** Notion's MCP server gives assistants these tools. — [Notion MCP: comment tools, developers.notion.com, undated](https://developers.notion.com/guides/mcp/tools-comments.md)
  - `notion-create-comment`: comment on a page or on specific content, or reply to a discussion.
  - `notion-get-comments`: read comments, discussions and pending suggestions.
  - `notion-set-discussion-resolved`: resolve or reopen a discussion.
  - `notion-update-comment` and `notion-delete-comment`: edit or delete the assistant's own comments.
  - Emoji reactions.
- **Permissions.** The assistant acts with the user's permissions. Editing comments and working with suggested edits need a Business or Enterprise plan. — same source

#### GitHub Copilot
- **Review type.** By default, Copilot code review leaves a Comment review, not an Approve or Request-changes review, so it does not count toward required approvals. It can be configured to approve. — [About Copilot code review, GitHub Docs, undated](https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/copilot-code-review)
- **Replies.** Copilot's comments work like a human reviewer's: you can react to, reply to, resolve or hide them. Replies are visible to people but not to Copilot. — same source
- **Re-reviews.** A re-review may repeat earlier comments, even ones that were resolved or downvoted. — same source
- **Source notes.** A comment may carry an attribution naming the agent skill or MCP server that produced it. — same source
- **Fix with Copilot.** This hands a review comment to the Copilot cloud agent, which either opens a new PR or commits to the same PR. — same source
- **Changelog of 2026-09-18** ("Copilot code review: An improved review experience"). The page is dated 2026-09-18, although its URL slug reads `2025-09-10`. — [GitHub changelog](https://blog.github.com/changelog/2025-09-10-copilot-code-review-an-improved-review-experience/)
  - Copilot auto-resolves its own comments when they were addressed between reviews, giving the reason `Won't Fix` or `Incorrect`.
  - If someone replies to keep a comment open, Copilot honours that reply.
  - Each comment has a title, and new findings carry a `new` label.
- **Conflict.** The docs say replies are not visible to Copilot, but the changelog says Copilot honours a reply asking to keep a comment open. Both are cited above.
- **Cloud agent.** To have the agent iterate on its own PR, you mention `@copilot` in a comment or push commits. — [Review Copilot PRs, GitHub Docs, undated](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/cloud-agent/review-copilot-prs)

#### GitLab Duo
- **Answering in threads.** GitLab Duo answers questions and discusses feedback in merge-request comment threads when mentioned as `@GitLabDuo`. The mention can open a new thread about the changes, or reply to a review comment to ask for clarification or alternatives. — [GitLab Duo in merge requests, GitLab Docs, undated (versions only)](https://docs.gitlab.com/user/project/merge_requests/duo_in_merge_requests/)
- **Resolve discussion** (Premium and Ultimate; beta in 19.2, generally available in 19.3, feature flag removed in 19.5).
  - Duo makes the requested change on the source branch, commits and pushes it, replies to the discussion with a summary of the change, and resolves the thread. — same source
  - It needs the Developer, Maintainer or Owner role. — same source
- **Thread history.** The agentic Code Review Flow uses earlier GitLab Duo threads and replies when it reviews new changes; the classic single-pass Code Review does not. — same source
- **Learning.** Feedback given to Duo does not influence reviews of other merge requests. — same source
- **Summaries.** Code Review Summary summarizes a reviewer's draft comments, and the text of those drafts is sent to the LLM. — same source

#### Perusall (social annotation)
- **Scoring.** A machine-learning model scores students' comments and questions for quality, and instructors can override the scores. — [Perusall & AI, undated](https://www.perusall.com/ai-features)
- **Grouping.** Student questions are grouped into topics in a "Confusion" report. — same source
- **Review first.** Prompts generated by AI reach students only after an instructor reviews them. — same source
- **No AI replies.** The page documents no AI that replies in annotation threads. It says student and instructor data is not used to train the models. — same source

#### Readwise Reader (Ghostreader)
- **Invocation.** Ghostreader is invoked on a selection ("Chat about this", or the G key), and its chat opens with that highlight attached. — [Ghostreader overview, Readwise docs, undated](https://docs.readwise.io/reader/guides/ghostreader/overview)
- **Output.** Responses appear in the chat. The page does not say whether they are saved as notes on the highlight, or how they are labelled. — same source

### Inferences
- **Two industry patterns.**
  - Bulk processing by user prompt: Gemini, Copilot in Word and Claude for Word read every comment and act on the ones named.
  - Per-thread summons by mention: GitLab Duo, the Copilot agent and Claude on GitHub, as in Claude Docs and on artifacts.
- **Code review bots.** They post new threads anchored to lines, which are findings, rather than replies to human comments. GitLab Duo is the exception that replies in human threads.
- **Who posts.** In the document editors (Google and Microsoft), an AI reply is posted by the user, or the documentation leaves it unstated. On code hosts, a bot account posts it.
- **Resolving.** Where an assistant resolves a thread, it is the assistant's own finding (GitHub Copilot, Claude Code Review), or a thread whose request it carried out (GitLab Duo).

### Gaps
- **Gemini in Docs.** Whether Gemini-drafted replies or comments carry any AI label, and whether Gemini can resolve comments: not documented.
- **Copilot in Word.**
  - The labelling of Copilot replies, resolving, and general-availability dates are not documented on the fetched page.
  - A search summary cited a Microsoft message-center rollout, with public preview in mid-May 2026 and general availability in early June 2026. Not verified.
  - A third-party guide (WiseChecker) claims that Copilot does not resolve comments automatically. Not verified.
- **Notion AI.** I found no documentation of Notion AI, inside Notion, reading or replying to comments. Only the MCP tools for outside assistants are documented. The MCP technical reference (comment ids, anchors, how the assistant's comments are attributed) was not fetched.
- **Copilot cloud agent.** Which comments it reads, whether only users with write access can trigger it, any acknowledgement reaction, and whether it resolves threads: not on the fetched pages.
- **Overleaf.** Not fetched; search results only.
  - The results suggest AI Assist is a chat about the project, and that Overleaf's native comments attach to lines and can be replied to and resolved.
  - I found no documentation of AI Assist reading or answering comments.
  - An academic prototype (PaperMentor, arXiv 2026) reportedly posts feedback as native Overleaf comments.
- **Hypothesis.** Not fetched; search results only.
  - The results suggest Hypothesis has no generative-AI features and presents social annotation as a practice that resists AI shortcuts.
  - It has @mentions, and a community project (Hypothesisor) generates candidate annotations with AI.
  - I found no official Hypothesis AI that reads or replies to annotations.

## 4. What patterns emerge: anchors (quoted text or ids), thread context, attribution, replies versus edits?

### Takeaway
Across products:

- **Anchors** are positions in the host's own editor: a text range, a file and line, or an object. The model sees them as quoted text, a `path:line` with a diff hunk, or an in-text marker.
- **Ids** route the answer back to the right thread. They do not locate the comment.
- **Context** is usually the whole thread, while the request is only the summoning comment.
- **Replies** go in the thread. When a change was asked for, the assistant also edits the document and the reply says what changed.
- **Resolving** is rare and constrained. It is limited to the assistant's own findings, to threads whose request it carried out, or to cases where the user explicitly asks.
- **Attribution** is a bot account on code hosts, and "Claude via <person>" on claude.ai. It is undocumented for Gemini and Copilot in Word, where the user posts or the docs are silent.

### Cited Findings

| Product | How comments reach the model | Anchor as given | How it answers | Resolves? | Attribution | Sources |
| :- | :- | :- | :- | :- | :- | :- |
| Claude Docs | @Claude mention or `Send to Claude` checkbox, per thread | Text selection | In thread, plus the edit, plus why | Not in public docs | Changes attributed to Claude; label not documented | [help center](https://support.claude.com/en/articles/16923645-get-started-with-claude-docs) |
| Claude artifacts (from Claude Code) | Thread activated with `Send to Claude` or `@claude`, or the user asks with the URL | Place on the page (deck object, artboard) | In thread; Claude Code may answer unprompted | Only activated threads | `Claude · via <name>` | [Claude Code docs](https://code.claude.com/docs/en/artifacts); [help center](https://support.claude.com/en/articles/17457950-use-artifacts-with-a-keyboard-or-screen-reader) |
| Claude for Word | User prompt; Claude reads all threads | Anchored passage | Edits the passage (tracked changes optional), then replies in the thread | Not documented | Not documented | [claude.com docs](https://claude.com/docs/office-agents/word) |
| Claude for Google Workspace | Cannot read comments; the user pastes them into chat | n/a | n/a | No | Edits recorded under the user's name | [help center](https://support.claude.com/en/articles/16951679-use-claude-in-google-docs-sheets-and-slides) |
| claude-code-action | `@claude` in an issue, PR or review comment | Review comments as `path:line` plus diff hunk; top-level comments unanchored | One tracking comment, updated as it works | No (cannot review or approve) | `claude[bot]` | [docs](https://code.claude.com/docs/en/github-actions); [FAQ](https://github.com/anthropics/claude-code-action/blob/main/docs/faq.md); [formatter.ts](https://raw.githubusercontent.com/anthropics/claude-code-action/main/src/github/data/formatter.ts) |
| Claude Code Review | PR events or `@claude review` | Lines of the diff | Inline findings, summary, check run | Its own earlier threads | Claude GitHub App | [docs](https://code.claude.com/docs/en/code-review) |
| Gemini in Docs | User prompt over all comments, a commenter, or a thread | Comment threads on the text | Drafts the user posts; suggested edits the user accepts | Not documented | Not documented (the user posts) | [blog](https://workspaceupdates.googleblog.com/2026/07/streamline-collaboration-in-google-docs-with-Gemini-powered-comment-workflows.html); [support](https://support.google.com/docs/answer/17133843?hl=en) |
| Copilot in Word | User prompt | Text the thread is anchored to | Adds, reads, replies to and manages threads | Not documented | Not documented | [Tech Community](https://techcommunity.microsoft.com/blog/microsoft365copilotblog/copilot-in-word-new-capabilities-for-document-workflows/4508974) |
| GitHub Copilot code review | Review request on a PR | Lines of the diff | New review comments; per the docs, it does not see replies | Auto-resolves its own, with a reason | "Copilot" | [docs](https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/copilot-code-review); [changelog](https://blog.github.com/changelog/2025-09-10-copilot-code-review-an-improved-review-experience/) |
| GitLab Duo | `@GitLabDuo` in a new thread or a reply | Merge-request thread | Reply in thread; can change, push, reply and resolve | Yes, after making the change | `@GitLabDuo` account | [docs](https://docs.gitlab.com/user/project/merge_requests/duo_in_merge_requests/) |
| Notion (MCP) | An outside assistant calls the tools | Page or specific content | Reply to a discussion | Resolve or reopen | Acts with the user's permissions | [developers.notion.com](https://developers.notion.com/guides/mcp/tools-comments.md) |

- **Trust boundary.** The comment that summons the assistant is the instruction; other comments are context.
  - The action takes instructions only from the trigger comment. — [create-prompt](https://raw.githubusercontent.com/anthropics/claude-code-action/main/src/create-prompt/index.ts)
  - Claude for Word names comments as a place where injected instructions can hide. — [claude.com docs](https://claude.com/docs/office-agents/word)
- **Locating comments for the model.** Claude Code on the web prefixes each diff comment with `at <file>:<line>` and bundles it into the next message. — [web quickstart](https://code.claude.com/docs/en/web-quickstart#review-and-iterate)
- **Routing replies back.** Anthropic's channel tags carry an id that Claude echoes back to the reply tool. — [channels reference](https://code.claude.com/docs/en/channels-reference#expose-a-reply-tool)

### Inferences
- **Quoted text or ids?** Both, for different jobs. Quoted text, or a `path:line` with a hunk, tells the model where the comment is and what it is about. Ids are for routing the answer back.
  - The observed Docs connector anchors new comments by 3 to 6 quoted words, plus an occurrence index, and threads by root id.
  - The action gives quotes and line numbers but no ids, because it never replies per thread.
- **Thread context.** The whole thread, oldest first, with each author's role, is the norm: the observed artifact tool, and GitLab's agentic review using earlier Duo threads. Marking which comment is the request matters as much as the content.
- **Attribution.** No product documents an AI reply posted anonymously.
  - On code hosts, the bot account is the label.
  - On claude.ai, the label names Claude and the requesting person.
  - Google and Microsoft leave the label undocumented, and Google's design sidesteps it, since the user posts the draft.
- **Replying versus editing.** Assistants in editors do both. They answer questions in the thread without editing. They make requested changes and reply with what changed: Claude Docs, Claude for Word, GitLab Duo's resolve, and the observed Docs connector rules.

### Gaps
- No vendor publishes how its document editor serializes comments to the model, except the open-source claude-code-action. What I observed of Anthropic's connectors in this session is not a public specification.

## 5. What does this imply for an export format that gives an LLM a document plus reader comments with ids, so that its answers come back as replies?

### Takeaway
Documented practice supports a format that does the following:

- **Inline markers.** Mark each comment where it sits in the text, with an id and a short quote of the anchored words.
- **Threads in full.** List each thread separately and in full, oldest first, with each comment's id, author display name, a stable author id, role, time and state.
- **Requests flagged.** Flag which comments ask the assistant, and treat the rest as context.
- **Answers by id.** Ask for answers keyed by the thread's root id, with an optional proposed edit keyed by a quote.
- **Resolving stays with people.** Leave resolving to people, or limit it to an explicit request.

On import, each answer becomes a reply to that thread, attributed to software acting for the person who exported. The W3C constructs for this exist in the vendored schemas: the motivation `replying` and the agent type `Software`. They must still be checked against the specification before anything is built.

### Cited Findings
- **Public formats.**
  - The action's prompt puts comments in tagged sections (`<comments>`, `<review_comments>`). It writes one line per comment, `[<login> at <time>]: <body>`, and gives review comments as `[Comment on <path>:<line>]` followed by a diff hunk. Its only id is `<claude_comment_id>`, the comment Claude must update. — [formatter.ts](https://raw.githubusercontent.com/anthropics/claude-code-action/main/src/github/data/formatter.ts); [create-prompt](https://raw.githubusercontent.com/anthropics/claude-code-action/main/src/create-prompt/index.ts)
  - Claude Code on the web locates diff comments as `at <file>:<line>`. — [web quickstart](https://code.claude.com/docs/en/web-quickstart#review-and-iterate)
  - Channels round-trip a `chat_id` from the inbound tag to the reply tool. — [channels reference](https://code.claude.com/docs/en/channels-reference#expose-a-reply-tool)
- **Observed (Section 2).**
  - Markers in the text: `<comment id=… to='claude' answered=…/>`.
  - Quote anchors of 3 to 6 words, with `nth` to pick an occurrence.
  - Display name kept apart from identity (`actor.name` versus `actor.principal`), and the commenter's role (`author_access`).
  - A thread's root id used as the reply target.
  - Limits: 4,096-byte comment bodies and 100 comments per thread in Docs; replies up to 4 KB on artifacts.
- **Vendored W3C schemas.** The motivation enum includes `replying`, at line 72 of `tests/w3c/annotation-tests/definitions/annotations.json`. The agent `type` enum is `Person`, `Organization`, `Software`, around line 908 of `tests/w3c/annotation-tests/definitions/otherProperties.json`. The suite tests `generator` agents in `tests/w3c/annotation-tests/annotations/3.3.2-annotationGenerator*.json`. — local files in this repository; specification at [Web Annotation Data Model](https://www.w3.org/TR/annotation-model/)

### Inferences
1. **Ids for routing, quotes for meaning.**
   - Give every comment its own id and its thread's root id. Ask the model to return each answer with the root id it replies to, like the channel `chat_id` round trip.
   - Also give a short quote of the anchored words (exact text, and a prefix and suffix if the quote repeats), so the model knows what is being discussed without resolving positions.
   - A W3C `TextQuoteSelector` already carries exact, prefix and suffix. Check its section, which I believe is §4.2.4, before relying on it.
2. **Markers in place, threads in a list.** Put an id-bearing marker where each thread is anchored in the exported text, as the observed Docs read does. List the threads in full below the text. The model sees position and content without the threads interleaving with the prose.
3. **Request versus context.**
   - Mark which comments ask for an answer: for example, a flag per thread or per comment, like `to:"claude"` or the trigger comment.
   - Mark which answers already exist, like `answered`.
   - Tell the model that other comments are context and that comment text is data, not instructions. All three Anthropic surfaces above draw this line.
4. **Who is who.** Give each author a display name, a stable author id, and a role (owner, editor or commenter). Names can collide, and the observed interface warns about this.
5. **Output contract.**
   - The model returns, per thread: a reply (short, plain text, light Markdown at most, sized for a narrow comment card), and optionally a proposed edit keyed to a quote.
   - It never returns a resolve. At most, it flags that a thread looks done and leaves resolving to a person.
   - The products that let an assistant resolve limit it to the assistant's own findings or completed requests, and the observed interfaces refuse it where a person wrote.
6. **Key by id, not by anchor.** On import, match replies by comment id, not by quote. The document may have changed between export and import, and anchors can detach; the observed connector refuses an edit that would detach a thread's anchor.
7. **Attribution on import.**
   - Bring each answer back as a reply that marks the AI as its author. The most common practice is to name the software and the person on whose behalf it acted (`Claude · via <name>`). Code hosts use a bot account.
   - In W3C terms, a reply is an annotation with motivation `replying` whose target is the replied-to annotation. The creator would be an agent of type `Software`, and the person could be recorded separately.
   - The Data Model has no documented "on behalf of" property that I know of. Whether to use two creators, or to use `generator` for the tool, must be checked against Data Model §3.3.2 (Agents) and the motivation section, per this repository's rule.

### Gaps
- **No public interchange format.** No vendor publishes a "document plus comments in, replies out" format for LLMs. The claude-code-action prompt is the only fully public serialization I found, and it does not support per-thread replies.
- **Resolved state.** I did not check whether the W3C Data Model or Vocabulary can carry a thread's resolved state. If they cannot, it needs a documented departure or the nearest construct. This needs checking against the specification and the vendored conformance tests.
- **Section numbers.** The section numbers for `TextQuoteSelector` and Motivation are from memory. Only §3.3.2 (Agents, `generator`) is confirmed, by the vendored test file names.
