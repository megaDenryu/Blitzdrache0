"""作る声を ONE.O.NET に頼んで置いた結果の型。`声を作って置く` が作り、`過不足の一覧を出す` が読んで出力する。"""

from dataclasses import dataclass

from 声の型 import 作る声


@dataclass(frozen=True)
class 作れなかった行:
    声: 作る声
    原因の文: str


@dataclass(frozen=True)
class 作った結果:
    作った数: int
    既にあった数: int
    作れなかった行List: tuple[作れなかった行, ...]
    送らなかった数: int
    全体の失敗: str | None
