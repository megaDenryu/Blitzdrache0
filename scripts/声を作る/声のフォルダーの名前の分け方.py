"""声のフォルダーの直下のファイルの名前を、台詞の識別子と照らして分ける。外とやりとりしない。
分け方は判断9(設計正本 _doc/設計/音の世界と声の再生.md)と、説明書 _doc/設計/人物定義の書き方.md の9節にある。
"""

from dataclasses import dataclass

from 声のファイルの名前の決まり import 書きかけの拡張子, 声の拡張子, find識別子, to声のファイルの名前
from 声の型 import 台詞の識別子


@dataclass(frozen=True)
class 声を置けない識別子:
    """台詞の識別子と大文字小文字だけが違う名前のファイルがあるため、Windows では声を置けない識別子。"""

    識別子: 台詞の識別子
    ファイルの名前: str


@dataclass(frozen=True)
class 声のフォルダーの名前の分け方:
    声のある識別子: frozenset[台詞の識別子]
    台詞の一覧に無い声: tuple[str, ...]
    名前が決まりに合わない声のファイル: tuple[str, ...]
    読まれない声のファイル: tuple[str, ...]
    書きかけの残り: tuple[str, ...]
    声を置けない識別子List: tuple[声を置けない識別子, ...]


def calc声のフォルダーの名前の分け方(名前List: tuple[str, ...], 台詞の識別子の集まり: set[台詞の識別子]) -> 声のフォルダーの名前の分け方:
    声のある: set[台詞の識別子] = set()
    一覧に無い: list[str] = []
    合わない: list[str] = []
    読まれない: list[str] = []
    書きかけ: list[str] = []
    置けない: list[声を置けない識別子] = []
    for 名前 in 名前List:
        if 名前.endswith(書きかけの拡張子):
            書きかけ.append(名前)
        elif 名前.endswith(声の拡張子):
            _声のファイルを分ける(名前, 台詞の識別子の集まり, 声のある, 一覧に無い, 合わない)
        elif 名前.lower().endswith(声の拡張子):
            読まれない.append(名前)
        置けない.extend(_置けない識別子を探す(名前, 台詞の識別子の集まり))
    置けない = [件 for 件 in 置けない if 件.識別子 not in 声のある]  # 小文字の名前の声がある識別子は、置く必要が無い
    return 声のフォルダーの名前の分け方(
        声のある識別子=frozenset(声のある),
        台詞の一覧に無い声=tuple(一覧に無い),
        名前が決まりに合わない声のファイル=tuple(合わない),
        読まれない声のファイル=tuple(読まれない),
        書きかけの残り=tuple(書きかけ),
        声を置けない識別子List=tuple(置けない),
    )


def _声のファイルを分ける(
    名前: str,
    台詞の識別子の集まり: set[台詞の識別子],
    声のある: set[台詞の識別子],
    一覧に無い: list[str],
    合わない: list[str],
) -> None:
    識別子 = find識別子(名前)
    if 識別子 is None:
        合わない.append(名前)
        return
    声のある.add(識別子)
    if 識別子 not in 台詞の識別子の集まり:
        一覧に無い.append(名前)


def _置けない識別子を探す(名前: str, 台詞の識別子の集まり: set[台詞の識別子]) -> list[声を置けない識別子]:
    小文字の名前 = 名前.lower()
    識別子 = find識別子(小文字の名前)
    if 識別子 is None or 識別子 not in 台詞の識別子の集まり or 名前 == to声のファイルの名前(識別子):
        return []
    return [声を置けない識別子(識別子=識別子, ファイルの名前=名前)]
