"""台詞の一覧・声の指定の表・声のフォルダーの名前から、声の揃い具合を決める。外とやりとりしない。
声のフォルダーの名前の分け方は判断7(設計正本 _doc/設計/音の世界と声の再生.md)にある。
"""

from dataclasses import dataclass
from pathlib import Path

from 声のフォルダー import 書きかけの拡張子, 台詞の識別子の名前の形
from 声の型 import 作る声, 台詞の一覧, 台詞の行, 台詞の識別子, 声の指定, 声の指定の表, 表が無い, 話者


@dataclass(frozen=True)
class 話者ごとの行の数:
    話者: 話者
    行の数: int


@dataclass(frozen=True)
class 揃い具合:
    台詞の行の数: int
    識別子の数: int
    声のある識別子の数: int
    声の無い台詞: tuple[台詞の行, ...]
    作る声List: tuple[作る声, ...]
    声の指定が無い話者: tuple[話者ごとの行の数, ...]
    表にあって台詞に無い話者: tuple[話者, ...]
    台詞の一覧に無い声: tuple[str, ...]
    名前が決まりに合わない声のファイル: tuple[str, ...]
    読まれない声のファイル: tuple[str, ...]
    書きかけの残り: tuple[str, ...]
    表が無いパス: Path | None


def 判定する揃い具合(台詞: 台詞の一覧, 表: 声の指定の表 | 表が無い, 声のフォルダーの名前: tuple[str, ...]) -> 揃い具合:
    声のある識別子 = {名前.removesuffix(".wav") for 名前 in 声のフォルダーの名前 if 台詞の識別子の名前の形.fullmatch(名前)}
    識別子の集まり = {行.識別子 for 行 in 台詞.行List}
    声の無い行 = tuple(行 for 行 in 台詞.行List if 行.識別子 not in 声のある識別子)
    名前の分け方 = _声のフォルダーの名前を分ける(声のフォルダーの名前, 識別子の集まり)
    return 揃い具合(
        台詞の行の数=len(台詞.行List),
        識別子の数=len(識別子の集まり),
        声のある識別子の数=len(識別子の集まり & 声のある識別子),
        声の無い台詞=声の無い行,
        作る声List=_作る声を決める(声の無い行, 表),
        声の指定が無い話者=_声の指定が無い話者を数える(声の無い行, 表),
        表にあって台詞に無い話者=_表にあって台詞に無い話者を探す(台詞, 表),
        台詞の一覧に無い声=名前の分け方[0],
        名前が決まりに合わない声のファイル=名前の分け方[1],
        読まれない声のファイル=名前の分け方[2],
        書きかけの残り=名前の分け方[3],
        表が無いパス=表.パス if isinstance(表, 表が無い) else None,
    )


def _声の指定を探す(表: 声の指定の表 | 表が無い, 対象: 話者) -> 声の指定 | None:
    return None if isinstance(表, 表が無い) else 表.find声の指定(対象)


def _作る声を決める(声の無い行: tuple[台詞の行, ...], 表: 声の指定の表 | 表が無い) -> tuple[作る声, ...]:
    決めた識別子: set[台詞の識別子] = set()
    作る: list[作る声] = []
    for 行 in 声の無い行:
        指定 = _声の指定を探す(表, 行.話者)
        if 指定 is None or 行.識別子 in 決めた識別子:
            continue
        決めた識別子.add(行.識別子)
        作る.append(作る声(識別子=行.識別子, 行=行, 声の指定=指定))
    return tuple(作る)


def _声の指定が無い話者を数える(声の無い行: tuple[台詞の行, ...], 表: 声の指定の表 | 表が無い) -> tuple[話者ごとの行の数, ...]:
    数: dict[話者, int] = {}
    for 行 in 声の無い行:
        if _声の指定を探す(表, 行.話者) is None:
            数[行.話者] = 数.get(行.話者, 0) + 1
    return tuple(話者ごとの行の数(話者=名前, 行の数=行の数) for 名前, 行の数 in 数.items())


def _表にあって台詞に無い話者を探す(台詞: 台詞の一覧, 表: 声の指定の表 | 表が無い) -> tuple[話者, ...]:
    if isinstance(表, 表が無い):
        return ()
    台詞の話者 = {行.話者 for 行 in 台詞.行List}
    return tuple(項目.話者 for 項目 in 表.項目List if 項目.話者 not in 台詞の話者)


def _声のフォルダーの名前を分ける(
    名前List: tuple[str, ...], 台詞の識別子の集まり: set[台詞の識別子]
) -> tuple[tuple[str, ...], tuple[str, ...], tuple[str, ...], tuple[str, ...]]:
    一覧に無い: list[str] = []
    合わない: list[str] = []
    読まれない: list[str] = []
    書きかけ: list[str] = []
    for 名前 in 名前List:
        if 名前.endswith(書きかけの拡張子):
            書きかけ.append(名前)
        elif 名前.endswith(".wav"):
            if 台詞の識別子の名前の形.fullmatch(名前) is None:
                合わない.append(名前)
            elif 台詞の識別子(名前.removesuffix(".wav")) not in 台詞の識別子の集まり:
                一覧に無い.append(名前)
        elif 名前.lower().endswith(".wav"):
            読まれない.append(名前)
    return tuple(一覧に無い), tuple(合わない), tuple(読まれない), tuple(書きかけ)
