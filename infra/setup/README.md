# Setup

The tofu in infra/ runs in the Infra workflow. It needs tokens and keys
first, and it can not set them up on its own. This folder does that. You
run it from your own host. No workflow runs it.

It sets up the `infra` and `infra-plan` environments. Only main can use
them. You must say yes to each run in `infra`. It sets up the `production`
environment too. The site is put up from it, on stable or by hand on main.

It sets up four tokens: one for the state, one for `infra`, one for
`infra-plan` and one to deploy the site. The `infra-plan` one can only
read, so a plan can not change what is in Cloudflare. It sets their
secrets too. Cloudflare will not let a token from a token add tokens of
its own. So the Infra workflow can not add them.

The tokens last 365 days. Run it again before 330 days are up. It then
sets up new tokens and will delete the old ones. Tofu in infra/ does not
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

4. Add two GitHub Apps on the muvastco page for new apps. Turn off the
   hook. Put each app on this repo only. Give each app the rights below:

   ```text
   jargonlint-infra       Actions, Administration, Environments, Secrets: Read and write
   jargonlint-infra-read  Actions, Administration, Environments, Secrets: Read-only
   ```

   For each app, add a private key. Then set it and the client ID:

   ```sh
   gh secret set INFRA_APP_CLIENT_ID --env infra --repo muvastco/jargonlint --body <client ID>
   gh secret set INFRA_APP_PRIVATE_KEY --env infra --repo muvastco/jargonlint <key.pem
   ```

   Use `--env infra-plan` for jargonlint-infra-read. Then delete each key
   file.

5. Delete the token from step 3.
6. Run the Infra workflow by hand on main. Read the plan, then say yes.

## Each new token

Add a token as in step 3. Run `just tofu-setup` with it. Then delete it.
