# Not included

The example does not need these parts. Add one when your app needs it.

| Part | When you need it | Where it goes |
|---|---|---|
| HTTPS | People use the app from another device. Without it, a phone cannot open the front end offline. | A reverse proxy |
| Login | Some people who can reach the server must not read or change everything. | A reverse proxy. If the app must know the user: `adapter-http`, with a port in `application` |
| Migration from SQLite to PostgreSQL | You switch the database of an app that already has data. | A use case in `application`, and a command in `cli` |
| Offline writes | People add data without a network. The example is read-only when it is offline. | The queue in `presentation`, its storage in `adapter-browser` |
| Router | The front end has more than one page. | `web/app`, with the current page as an input of `presentation`. `adapter-http` and the service worker (`web/app/vite.config.ts`) must know the new URLs |
| Query cache | Many pages load data of their own. The example loads everything with one request. | `web/app` |
| Combobox and menu | A list needs a search. The example uses `<select>`. | `web/app`, for example with `@kobalte/core` 2 |
| Translations | The app needs languages other than English. | The texts in `presentation`, `web/app` and `cli`, and the error messages in the crates |
