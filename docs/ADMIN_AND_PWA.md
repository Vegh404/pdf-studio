# Admin Dashboard and Offline Support

## Accounts

There is no default account and no sign-up page. Accounts are created on the server:

```sh
pdf-studio-api create-admin <name>            # can view and change settings
pdf-studio-api create-admin <name> --viewer   # can only view
```

The command prints a random password once. Running it again for the same name sets a new password and signs that account out everywhere. The password can be changed in the dashboard under **Settings**.

## Sessions

- The session token is 256 random bits in the cookie `pdf_admin`: `HttpOnly`, `SameSite=Strict`, limited to `/api/admin`, and `Secure` in production. The database only stores its SHA-256 hash.
- A session lasts 8 hours. Signing out revokes it on the server.
- Passwords are stored as Argon2id hashes. New passwords need at least 12 characters.
- After 10 failed attempts for one name within 5 minutes, further attempts are refused until those 5 minutes have passed. Existing and unknown names behave the same. The counter is kept in memory per API process, and somebody who keeps guessing can delay a real sign-in. A limit per IP address is planned.

## What the dashboard shows

| Section | Content |
|---|---|
| Overview | Job totals, jobs per day, tool usage, and the state of PostgreSQL, the workers, and temporary storage |
| Jobs | Filter by status, tool, and date |
| Errors | Failures grouped by error code, and files that could not be deleted yet |
| Activity | Sign-ins, failed sign-ins, and changes made by administrators; kept for 180 days |
| Settings | Upload limit, retention, and password |

File names, document contents, and tokens are never sent to the dashboard. Every number comes from the database; an empty period shows an empty state.

- **Job records are kept for 30 days**, so 30 days is the longest period.
- *Not continued* means that the files expired before they were processed.
- A result that the user deletes early still counts as successful.
- `UTC_OFFSET_HOURS` decides when a new day starts.
- The processing worker checks that all engines exist when it starts, so an active worker means that the engines were found.

## Settings

- **Upload limit:** from 1 MB to `MAX_UPLOAD_MB`, which stays the upper limit.
- **Retention:** 5 to 30 minutes. It applies to jobs whose first file is uploaded after the change. The expiry time of existing files never changes.

Values saved in the dashboard take precedence over `.env`.

## Offline support

The production build includes `sw.js`, a small service worker in `frontend/sw.js`. `frontend/pwa.ts` adds the list of files during the build.

- Only the application shell is cached: HTML, scripts, styles, fonts, and images of the site.
- Requests to `/api` are never handled, so documents, results, downloads, and job data are not cached. Page visits to `/admin` always go to the network.
- Without a connection the site opens and explains that files need the internet. Tools do not work offline.
- A new version becomes active after all tabs of the old version are closed.

The service worker is not active under `npm run dev`. To try it, run `npm run build` and `npm run preview`. Browsers only allow installation over HTTPS or on `localhost`. The web server must send `sw.js` and `index.html` with `Cache-Control: no-cache`.
