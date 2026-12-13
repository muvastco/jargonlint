# Who runs the repo

## Owner

`MUVAST PTY LTD` is the owner of the repo, the name and the site. The owner
picks the people who can review. If the reviewers can not pick one plan, the
owner has the last say.

## Who can do what

| Who | What they can do |
| --- | --- |
| User | Use the tool, and open issues |
| Author | Send a change as a PR |
| Reviewers | Review and merge PRs, label issues, and make a release |
| Owner | Add or drop one of the reviewers, and change the rules on this page |

## Reviewers

Each of the reviewers can write to the repo on GitHub. The owner picks who can.
The file [`CODEOWNERS`](CODEOWNERS) has the list, in the form GitHub can read.

## How we pick

- A change needs a review by one of the reviewers.
- An author must wait for that review to merge their own PR.
- When only one name can write to the repo, that one can merge their own PR.
  The CI must pass first.
- Open an issue first for a new rule, a change to the config, or a change that
  can break a user. Keep the issue open for 7 days. Then each of the reviewers
  has time to write back.
- We try to pick one plan that all the reviewers like.
- If we can not, each of the reviewers has one say. The plan with the most
  reviewers is the plan we use.
- If two of them have the same count, the owner picks.

## How to join the reviewers

We ask an author to join when they:

- sent good changes for 90 days or more
- give a good review of the PRs of other people
- keep to the [code of conduct](CODE_OF_CONDUCT.md)

One of the reviewers opens an issue with the name. The owner will write yes or
no. To join, turn on two step login on GitHub. Set up a key too, so GitHub can
verify each commit.

## How to leave the reviewers

You can leave at any time. The owner can drop one of the reviewers after 365
days with no work. The owner can drop one who did not keep to the code of
conduct.

## Change this page

Send a PR. The owner must approve the change.
