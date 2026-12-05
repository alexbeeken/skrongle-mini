# Documentation

Skrongle is a learning app with lessons, quizzes, phone sessions and games,
all driven by JSON course files.

## Guides

- [Getting started](getting-started): what the app is, the five ways to
  study (Study, Review, Play, Lessons, AI tutoring) and when a lesson counts as passed.
- [How a course is built](course-structure): a course folder, `course.json`,
  lesson files and which field switches on which feature, with examples
  from the Spanish course.
- [Building and generating courses](making-courses): the editor, adding
  files, generating a course with AI, sharing a course, fixing validation
  errors.
- [Connect an AI assistant](connect-an-assistant): let Claude Code, Claude
  or ChatGPT make courses for you, on a home network or through a domain.
- [FAQ](faq) — API keys, missing games, sharing, AI agents.

## Reference

- [Course format](course-format): every field and rule of `course.json` and
  lesson files. Give it to an LLM and it can write a course. Also as
  [raw Markdown](course-format.md) and a [JSON Schema](course.schema.json).
- [Features](features): what each part of the app does and which lesson
  fields it reads: Lessons, Quizzes, Study, Review, Games, Map, Vocabulary,
  History.
- [The learner path](features-learner-path): the course home's list of what
  to do next, and the rule that orders it.
- [Progress across modes](progress): the pass rule, and the API (and brief)
  for AI agents that teach the learner.
- [Languages (i18n)](i18n): the app's own text in the learner's language:
  one `i18n/<code>.yaml` per language, the pickers, how code reads it, and
  how a course gets translated (a translated copy).
- [Data inventory](data-inventory): what is stored about a learner, where,
  why, what leaves the server and for how long.

## Self-hosting

- [Set up Skrongle on a new Raspberry Pi](setup-home-wifi): start here. The
  one install path, from a new Pi to a private Skrongle with your account,
  two-factor sign-in, invitations and a backup.
- [Set up a classroom box](setup-classroom): a Pi that is its own Wi-Fi,
  or joins a small access point, for a room with no router and no internet.
- [Away from home with Tailscale](setup-tailscale): reach your Pi from
  anywhere over a private link.
- [Self-hosting reference](self-hosting): every setting and
  command; [Self-hosting FAQ](self-hosting-faq) for when something is off.

## For LLMs

[`/llms.txt`](/llms.txt) lists the pages an LLM needs to write a course.
Every page here is also raw Markdown. Add `.md` to its address.

## For developers

Working on the code? See [Architecture](architecture) and
[Testing locally](testing). Packagers: the [DietPi page](dietpi), written
to be copied into the DietPi documentation.
