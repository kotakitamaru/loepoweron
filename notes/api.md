# LOE API

Site https://poweron.loe.lviv.ua/ is a React SPA; data comes from JSON APIs.

## Schedule (api.loe.lviv.ua)

- `GET https://api.loe.lviv.ua/api/menu_items/238` — Today (~2 KB)
- `GET https://api.loe.lviv.ua/api/menu_items/256` — Tomorrow (empty `rawHtml` until published)
- `GET https://api.loe.lviv.ua/api/menus?page=1&type=photo-grafic` — whole menu incl.
  "Arhiv" item (id 241) with ~860 past updates since 2024-07. ~2.4 MB, don't poll it.
- `GET .../menus?page=1&type=power-group` — group list (stale, only 1.1–3.2).

Item fields: `rawHtml` (schedule text), `imageUrl` (PNG at `https://api.loe.lviv.ua{imageUrl}`).

`rawHtml` lines, each in `<p>`:

```
Графік погодинних відключень на 10.12.2026
Інформація станом на 04:25 10.12.2026
Група 1.1. Електроенергії немає з 10:00 до 13:00.
Група 1.2. Електроенергії немає з 02:30 до 04:30, з 16:00 до 18:00.
Група 1.1. Електроенергія є.
```

- Groups 1.1–6.2 (12 groups). Up to 5+ intervals per group.
- End time can be `24:00`.
- Schedule is republished several times a day; "станом на" changes each time.

## Address → group (power-api.loe.lviv.ua/api)

API Platform; send `Accept: application/json` with `pagination=false` to get a plain array
(default is JSON-LD `hydra:member`, 30 per page). Since Dec 2026 `pw_streets` ignores `Accept`
and always answers JSON-LD, so the app reads both shapes. The site's /shedule-off search does:

1. `GET pw_cities?pagination=false` — all ~2000 cities/villages (~30 KB): `id`, `name`,
   `otg.name` (community; tells apart villages with the same name). Filtered locally.
2. `GET pw_streets?pagination=false&city.id=693` — the city's streets (Lviv: 1659, ~50 KB).
3. `GET pw_accounts?pagination=false&city.id=693&street.id=12783` — one entry per electricity
   account, i.e. per flat (Shevchenka T.: 10 882 accounts, 400 buildings, ~220 KB gzipped).
   Group by `buildingName`; `chergGpv` is the hourly-schedule group, e.g. `"1.1"`, or
   `"Не входить"`, `"Інший ОСР"`, null. ~1 in 8 buildings has several groups (flats differ).
   `buildingName=` filters by exact building.

Rate-limited (Cloudflare): ~3 quick requests in a row → `429`. Fine for a user clicking
through the search and for one check a day.

Other endpoints: `pw_otgs`, `pw_accidents`, `check-light?number=`, `pw_accounts?acc=&name=`.
