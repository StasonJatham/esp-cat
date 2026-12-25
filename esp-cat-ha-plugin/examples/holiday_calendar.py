from collections import defaultdict
from datetime import date, timedelta
from pathlib import Path

import holidays
from dateutil.easter import EASTER_ORTHODOX, easter
from hijridate import Gregorian
from pyluach.dates import GregorianDate

D = timedelta(days=1)
days: defaultdict[date, list[str]] = defaultdict(list)


def add(day: date, outfit: str, length: int = 1) -> None:
    for i in range(length):
        choices = days[day + i * D]
        if outfit not in choices:
            choices.append(outfit)


def national(
    country: str, year: int, mapping: dict[str, str], categories: list[str] | None = None
) -> None:
    events = holidays.country_holidays(
        country, years=year, language="en_US", observed=False, categories=categories
    )
    for day, labels in events.items():
        for label in labels.split("; "):
            name = label.removesuffix(" (estimated)")
            if name in mapping:
                add(day, mapping[name])
            if name == "Dussehra":
                add(day - 9 * D, "J", 9)
            if name == "Diwali":
                add(day - 2 * D, "G", 5)
            if name == "Chinese New Year (Spring Festival)" and name not in events.get(day - D, ""):
                add(day + 14 * D, "F")


def calendar_year(year: int, naw: int, twins: int, paryushan: int) -> None:
    def at(md: int) -> date:
        return date(year, md // 100, md % 100)

    for outfit, dates in {
        "A": (107, 1224, 1225, 1226),
        "B": (201, 303, 321, 408, 501),
        "D": (202, 813, 814, 815, 1221),
        "E": (208, 413, 414, 415, 1208),
        "F": (101, 102, 103, 203, 707, 928, 1115),
        "H": (414, 621, 801, 922, 1002, 1123),
        "I": (215, 616, 1031, 1102),
        "K": (106, 119, 325, 815, 1101, 1206, 1208),
        "L": (101, 1231),
    }.items():
        for md in dates:
            add(at(md), outfit)
    add(at(1226), "D", 7)
    for week in range(4):
        add(at(1127) + ((6 - at(1127).weekday()) % 7 + 7 * week) * D, "D")
    for pascha in (easter(year), easter(year, EASTER_ORTHODOX)):
        for offset, outfit in [
            (-7, "B"),
            (-3, "I"),
            (-2, "I"),
            (0, "B"),
            (1, "B"),
            (39, "K"),
            (49, "K"),
        ]:
            add(pascha + offset * D, outfit)
    add(easter(year) - 46 * D, "I")
    add(easter(year) + 60 * D, "K")
    add(easter(year, EASTER_ORTHODOX) - 48 * D, "I")
    for offset, outfit in [
        (0, "B"),
        (31, "B"),
        (39, "B"),
        (42, "B"),
        (64, "K"),
        (70, "I"),
        (111, "I"),
        (250, "K"),
        (252, "I"),
    ]:
        add(at(300 + naw) + offset * D, outfit)
    add(at(twins), "K", 2)
    add(at(paryushan), "I", 8)
    national(
        "IN",
        year,
        {
            "Vaisakhi": "H",
            "Makar Sankranti": "H",
            "Pongal": "H",
            "Onam": "H",
            "Chhath Puja": "H",
            "Guru Nanak's Birthday": "K",
            "Guru Gobind Singh's Birthday": "K",
            "Maha Shivaratri": "I",
            "Holi": "J",
            "Ram Navami": "J",
            "Mahavira's Birthday": "E",
            "Buddha Purnima": "E",
            "Janmashtami (Vaishnava)": "J",
            "Janmashtami": "J",
            "Dussehra": "J",
            "Diwali": "G",
            "Ugadi": "B",
            "Rath Yatra": "J",
            "Parsi New Year": "B",
            "Basant Panchami / Shri Panchami": "B",
            "Raksha Bandhan": "J",
            "Ganesh Chaturthi / Vinayak Chaturthi": "J",
            "Holika Dahan": "J",
        },
        categories=["public", "optional"],
    )
    national("TH", year, {"Visakha Bucha": "E", "Makha Bucha": "D", "Asarnha Bucha": "E"})
    national("ID", year, {"Day of Silence": "I", "Vesak Day": "E"})
    national(
        "CN",
        year,
        {
            "Chinese New Year (Spring Festival)": "F",
            "Dragon Boat Festival": "F",
            "Mid-Autumn Festival": "F",
            "Tomb-Sweeping Day": "I",
        },
    )
    day = at(101)
    while day.year == year:
        jewish = GregorianDate.from_pydate(day).to_heb().holiday()
        for code, names in {
            "D": ("Chanuka", "Lag Ba'omer"),
            "H": ("Pesach", "Rosh Hashana", "Succos", "Shavuos", "Shmini Atzeres", "Simchas Torah"),
            "B": ("Tu B'shvat",),
            "I": ("Yom Kippur", "9 of Av", "Taanis Esther"),
            "J": ("Purim", "Shushan Purim"),
        }.items():
            if jewish in names:
                add(day, code)
        h = Gregorian.fromdate(day).to_hijri()
        md = h.month * 100 + h.day
        if md in (110, 1209):
            add(day, "I")
        elif h.month == 9 or md in (101, 312, 727, 815, 1001, 1002, 1003, 1210, 1211, 1212, 1213):
            add(day, "C")
        day += D


years = [
    (21, 1110, 908),
    (21, 1030, 828),
    (20, 1019, 817),
    (20, 1107, 904),
    (20, 1028, 825),
    (21, 1017, 913),
    (20, 1104, 902),
    (20, 1024, 822),
    (20, 1112, 909),
    (21, 1101, 829),
]
for y, args in enumerate(years, 2026):
    calendar_year(y, *args)

package = Path(__file__).with_name("esp_cat_helpers.example.yaml")
header = '      - name: "Büro Panel Holiday"'
source, marker, tail = package.read_text().partition('      - name: "Büro Panel Wetter"')
if not marker or source.count(header) != 1:
    raise ValueError("Unexpected helper layout")
source = source.split(header)[0]
if not ("A" in days[date(2026, 12, 24)] and "G" in days[date(2026, 11, 8)]):
    raise ValueError("Calendar date mismatch")
if not ("F" in days[date(2027, 2, 20)] and "B" in days[date(2027, 3, 28)]):
    raise ValueError("Calendar date mismatch")
lines = []
for year in range(2026, 2026 + len(years)):
    entries = [
        f"{d.month * 100 + d.day}:'{''.join(days[d])}'" for d in sorted(days) if d.year == year
    ]
    if len(entries) <= 120 or set("ABCDEFGHIJKL") != set(
        "".join("".join(days[d]) for d in days if d.year == year)
    ):
        raise ValueError(f"Incomplete calendar for {year}")
    lines.append(f"            {year}: {{")
    lines.extend(
        "              " + ", ".join(entries[i : i + 10]) + "," for i in range(0, len(entries), 10)
    )
    lines.append("            },")
block = (
    header
    + """
        unique_id: buero_panel_holiday
        default_entity_id: sensor.buero_panel_holiday
        state: >-
          {% set today = now() %}
          {% set calendar = {
"""
    + "\n".join(lines)
    + """
          } %}
          {% set outfits = dict(A='christmas', B='bloom', C='crescent', D='candle',
             E='lotus', F='lantern', G='diya', H='harvest', I='quiet', J='confetti',
             K='starry', L='evergreen') %}
          {% set options = calendar.get(today.year, {}).get(today.month * 100 + today.day, '') %}
          {{ outfits[options[today.hour % (options | length)]] if options else 'off' }}
"""
)
package.write_text(source + block + marker + tail)
