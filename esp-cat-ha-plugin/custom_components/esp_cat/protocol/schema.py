from __future__ import annotations

from dataclasses import dataclass
from typing import Any, Final


@dataclass(frozen=True, slots=True)
class EntityRole:
    key: str
    section: str
    optional: bool = True


ENTITY_ROLES: tuple[EntityRole, ...] = (
    EntityRole("meeting_entity", "core"),
    EntityRole("meeting_elapsed_entity", "core"),
    EntityRole("meeting_last_start_entity", "core"),
    EntityRole("meeting_last_end_entity", "core"),
    EntityRole("meeting_total_entity", "core"),
    EntityRole("coffee_kind_entity", "core"),
    EntityRole("coffee_entity", "core"),
    EntityRole("coffee_program_entity", "core"),
    EntityRole("door_entity", "core"),
    EntityRole("visitor_entity", "core"),
    EntityRole("visitor_property_entity", "core"),
    EntityRole("visitor_camera_entity", "core"),
    EntityRole("guard_entity", "core"),
    EntityRole("temperature_entity", "climate"),
    EntityRole("cold_entity", "climate"),
    EntityRole("hot_entity", "climate"),
    EntityRole("cold_temperature_entity", "climate"),
    EntityRole("humidity_entity", "climate"),
    EntityRole("sun_entity", "climate"),
    EntityRole("wan_down_entity", "events"),
    EntityRole("wan_up_entity", "events"),
    EntityRole("internet_entity", "events"),
    EntityRole("holiday_entity", "events"),
    EntityRole("rain_entity", "events"),
    EntityRole("parcel_entity", "events"),
    EntityRole("stock_0_entity", "stocks"),
    EntityRole("stock_slot_entity", "stocks"),
    EntityRole("stock_price_entity", "stocks"),
    EntityRole("stock_change_entity", "stocks"),
    EntityRole("stock_1_entity", "stocks"),
    EntityRole("stock_2_entity", "stocks"),
    EntityRole("stock_3_entity", "stocks"),
)
ENTITY_FIELDS: tuple[str, ...] = tuple(role.key for role in ENTITY_ROLES)
STOCK_FIELDS: tuple[str, ...] = (
    "stock_0_entity",
    "stock_1_entity",
    "stock_2_entity",
    "stock_3_entity",
)
ROLES_BY_SECTION: dict[str, tuple[EntityRole, ...]] = {
    section: tuple(role for role in ENTITY_ROLES if role.section == section)
    for section in dict.fromkeys(role.section for role in ENTITY_ROLES)
}

TRUTHY_STATES = frozenset(
    {"on", "true", "yes", "1", "home", "open", "occupied", "active", "detected"}
)
RAIN_STATES = frozenset({"rainy", "pouring", "lightning-rainy", "snowy-rainy", "hail"})
DAY_STATES = frozenset({"above_horizon", "on", "day", "true"})

MAX_TEMP = 99.9
MAX_HUMIDITY = 100.0
MAX_SPEED = 9999.9
MAX_TOTAL_MINUTES = 5999
LAST_SESSION_MAX_AGE = 8 * 86400

REPLAY_FIELDS: Final = ("replay_camera", "replay_zone", "replay_topic")


DEFAULTS: dict[str, Any] = {
    **dict.fromkeys(ENTITY_FIELDS, ""),
    "host": "",
    "port": 8080,
    "api_key": "",
    "push_interval": 5,
    "coffee_trigger_state": "on",
    "bonus_seconds": 60,
    "coffee_window_minutes": 10,
    "coffee_espresso_states": "Espresso",
    "coffee_latte_states": "Latte Macchiato, Latte",
    "coffee_coffee_states": "Coffee, Kaffee",
    "door_delay_minutes": 10,
    "visitor_framing": "fit",
    "replay_camera": "",
    "replay_zone": "",
    "replay_topic": "frigate/reviews",
    "sun_entity": "sun.sun",
    "cold_threshold": 19.0,
    "hot_threshold": 26.0,
    "ai_base_url": "",
    "ai_model": "",
    "ai_api_key": "",
    "ai_timeout_seconds": 15,
    "ai_system_prompt": "",
    "ai_temperature": 0.4,
    "ai_max_tokens": 0,
    "ai_json_schema": True,
    "reaction_rules": [],
    "panel_widgets": {},
}


STATUS_DISABLED = "disabled"
MODE_ON = "on"
MODE_OFF = "off"
SIGNAL_ORDER = "rpkh"
COFFEE_KIND_COFFEE = "coffee"
COFFEE_KIND_ESPRESSO = "espresso"
COFFEE_KIND_LATTE_MACCHIATO = "latte_macchiato"
COFFEE_KINDS: tuple[str, ...] = (
    COFFEE_KIND_COFFEE,
    COFFEE_KIND_ESPRESSO,
    COFFEE_KIND_LATTE_MACCHIATO,
)
COFFEE_SIGNAL_LETTERS: dict[str, str] = {
    COFFEE_KIND_COFFEE: "k",
    COFFEE_KIND_ESPRESSO: "e",
    COFFEE_KIND_LATTE_MACCHIATO: "l",
}
COFFEE_KIND_FIELDS: tuple[tuple[str, str], ...] = (
    (COFFEE_KIND_ESPRESSO, "coffee_espresso_states"),
    (COFFEE_KIND_LATTE_MACCHIATO, "coffee_latte_states"),
    (COFFEE_KIND_COFFEE, "coffee_coffee_states"),
)


HOLIDAY_OUTFITS = {
    "A": ("christmas|weihnachten|heiligabend|christmas eve|orthodox christmas|nativity"),
    "B": (
        "bloom|easter|ostern|ostersonntag|pascha|orthodox easter|palm sunday|ostara|beltane|"
        "vasant panchami|ridvan|naw ruz|nowruz|jamshedi navroz|navroz|parsi new year|"
        "tu bishvat|hana matsuri|hanami|imbolc|ugadi|gudi padwa|vishu|vaisakhadi|hinamatsuri|"
        "khordad sal|ayyám-i-há|red wednesday|çarşema sor"
    ),
    "C": (
        "crescent|ramadan|ramazan|ramadan begins|eid al fitr|eid ul fitr|zuckerfest|"
        "eid al adha|eid ul adha|opferfest|islamic new year|hijri new year|mawlid|"
        "mawlid al nabi|laylat al qadr|isra and miraj|lailat al miraj|shab e barat|"
        "eid al ghadeer"
    ),
    "D": (
        "candle|hanukkah|chanukah|chanukka|advent|candlemas|kwanzaa|yule|lucia|st lucia day|"
        "obon|loy krathong|makha bucha|magha puja"
    ),
    "E": (
        "lotus|vesak|wesak|buddha purnima|buddha jayanti|buddha day|buddha's birthday|"
        "bodhi day|rohatsu|asalha puja|asarnha bucha|kathina|losar|saga dawa|dharma day|"
        "mahavir jayanti|mahavira jayanti|guru purnima|songkran|poson|ullambana"
    ),
    "F": (
        "lantern|lunar new year|chinese new year|chinesisches neujahr|spring festival|tet|"
        "seollal|lantern festival|yuan xiao|dragon boat festival|mid autumn festival|"
        "moon festival|chuseok|qixi|double ninth festival|jade emperor's birthday|"
        "laozi birthday|confucius birthday|shogatsu|oshogatsu|setsubun|tanabata|"
        "shichi go san|kanname sai|tsukimi"
    ),
    "G": (
        "diya|diwali|deepavali|bandi chhor divas|bandi chhor divas day|dhanteras|"
        "lakshmi puja|kali puja|dev diwali|tihar|kartik purnima|karthigai deepam|"
        "naraka chaturdashi"
    ),
    "H": (
        "harvest|vaisakhi|baisakhi|pongal|makar sankranti|onam|bihu|rosh hashanah|"
        "rosch haschana|sukkot|sukkoth|laubhüttenfest|shavuot|schawuot|pesach|passover|"
        "pessach|shemini atzeret|simchat torah|lammas|lughnasadh|mabon|erntedank|mehregan|"
        "sadeh|yalda|niiname sai|litha|chhath puja|govardhan puja"
    ),
    "I": (
        "quiet|yom kippur|jom kippur|tisha b'av|yom hashoah|good friday|karfreitag|"
        "ash wednesday|aschermittwoch|lent|clean monday|holy thursday|maundy thursday|"
        "all souls day|ashura|arbaeen|day of arafah|hajj|paryushan|paryushana|samvatsari|"
        "das lakshan|maha shivaratri|mahashivratri|nirvana day|parinirvana day|nyepi|"
        "qingming|hungry ghost festival|martyrdom of the bab|ascension of bahaullah|"
        "ascension of abdul baha|guru arjan martyrdom day|samhain|fast of esther|vassa"
    ),
    "J": (
        "confetti|holi|holika dahan|purim|hola mohalla|raksha bandhan|bhai dooj|durga puja|"
        "navratri|navaratri|dussehra|vijayadashami|dasara|dashain|ganesh chaturthi|"
        "janmashtami|krishna janmashtami|ram navami|rama navami|hanuman jayanti|rath yatra|"
        "thaipusam"
    ),
    "K": (
        "starry|epiphany|heilige drei könige|theophany|pentecost|pfingsten|ascension day|"
        "christi himmelfahrt|all saints day|allerheiligen|corpus christi|fronleichnam|"
        "assumption of mary|mariä himmelfahrt|immaculate conception|annunciation|timkat|"
        "meskel|guru nanak jayanti|guru nanak gurpurab|gurpurab|guru gobind singh jayanti|"
        "guru granth sahib prakash divas|birth of the bab|birth of bahaullah|"
        "twin holy birthdays|declaration of the bab|day of the covenant|ridvan festival|"
        "st nicholas day|nikolaus"
    ),
    "L": (
        "evergreen|winter solstice|new year|new year's day|neujahr|new year's eve|silvester|"
        "st patrick's day|midsummer|orthodox new year|summer solstice"
    ),
}
