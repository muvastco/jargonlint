# Setup

The files in tofu/ run in the Tofu workflow. It needs tokens and keys
first, and it can not set them up on its own. This folder does that. You
run it from your own host. No workflow runs it.

It sets up one environment for all of the runs: `production`.
Only main can use it, so no other branch can read its secrets. Each
release sets up the site from stable, in a run on main. The Tofu workflow
runs in it too.

It sets up three tokens: one for the state, one for tofu and one to
deploy the site. The deploy one can only put up the site. It sets their
secrets too. Cloudflare will not let a token from a token add tokens of
its own. So the Tofu workflow can not add them.

A push to main only runs a plan. The run fails if the plan has changes.
Read the plan, then run the Tofu workflow by hand on main to apply it.

The tokens last 365 days. Run it again before 330 days are up. It then
sets up new tokens and will delete the old ones. The files in tofu/ do not
own the tokens. So a bad plan can not lock tofu out.

## The first run

1. Add the zone to Cloudflare. Turn on R2.
2. Set up a key for the state. Keep it in a place of your own. Without it,
   no one can read the state:

   ```sh
   openssl rand -base64 32
   ```

3. In Cloudflare, add an account token with the rights below. Then run it:

   ```text
   Account API Tokens Write
   Workers R2 Storage Write
   Zone Read
   ```


   ```sh
   export CLOUDFLARE_API_TOKEN=... CLOUDFLARE_ACCOUNT_ID=... TF_VAR_state_key=...
   just tofu-setup
   ```

   It sets up the state bucket if it has to. Then it shows the plan. Read
   it, then say yes.

4. Add a GitHub App on the muvastco page for new apps. Turn off the
   hook. Put the app on this repo only. Give it the rights below:

   ```text
   jargonlint-tofu  Actions, Administration, Environments: Read and write
   ```

   Add a private key. Then set it and the client ID:

   ```sh
   gh secret set TOFU_APP_CLIENT_ID --env production --repo muvastco/jargonlint --body <client ID>
   gh secret set TOFU_APP_PRIVATE_KEY --env production --repo muvastco/jargonlint <key.pem
   ```

   Then delete the key file.

5. Delete the token from step 3.
6. Run the Tofu workflow by hand on main. It runs the plan and the apply in one go.

## Each new token

Add a token as in step 3. Run `just tofu-setup` with it. Then delete it.
