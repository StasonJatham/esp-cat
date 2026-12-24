from datetime import date
from typing import Self

class HebrewDate:
    def holiday(self) -> str | None: ...

class GregorianDate:
    @classmethod
    def from_pydate(cls, date: date) -> Self: ...
    def to_heb(self) -> HebrewDate: ...
