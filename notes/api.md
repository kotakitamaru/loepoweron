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

## Other (power-api.loe.lviv.ua/api), unused so far

`pw_otgs`, `pw_cities?otg.id=`, `pw_streets?city.id=`, `pw_accounts?city.id=&street.id=`
(address → group lookup), `pw_accidents`, `check-light?number=`.
