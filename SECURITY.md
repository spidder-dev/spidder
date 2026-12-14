# Security

## Reporting a problem

Please don't report a security problem in a public issue. Report it privately instead:

- on GitHub, through **[Report a vulnerability](https://github.com/spidder-dev/spidder/security/advisories/new)** (the Security tab of this repository), or
- by email to **thecodeheist01@gmail.com**.

Say what is affected, which version (`spidder --version` names it), and how to reproduce the problem. We'll reply as soon as we can, keep you updated until it's fixed, and credit you in the release notes unless you'd rather not be named.

## What counts

spidder writes the JavaScript that runs in the browsers of everyone who uses an app built with it, and its tools run on developers' machines. Examples of problems worth a private report:

- compiled code that puts text into the page as HTML, so that a user's input could run a script;
- compiled code that sends data somewhere the app didn't ask it to;
- `spidder dev` serving files from outside the project, or accepting requests from other machines when it shouldn't;
- anything in this repository's release process that could let someone publish a package that isn't ours.

Problems in `spidder.ui`'s components can be reported the same way, or to [spidder-dev/components](https://github.com/spidder-dev/components/security/advisories/new).

## Supported versions

Fixes go into the newest release of [spidder](https://pypi.org/project/spidder/). `pip install -U spidder` gets it.
