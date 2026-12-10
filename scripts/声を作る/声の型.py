"""声を作る道具が部品の間で受け渡す値の型。外から読んだ JSON は、読んだ所で1回だけこれらの型へ読み替える。"""

from dataclasses import dataclass
from enum import Enum
from pathlib import Path
from typing import NewType

台詞の識別子 = NewType("台詞の識別子", str)  # 16桁の小文字の16進
話者 = NewType("話者", str)  # 会話の行の話し手の名前。ONE.O.NET の speaker とは別の物である
人物の識別子 = NewType("人物の識別子", str)


class 会話の種類(Enum):
    会話 = "会話"
    再度の会話 = "再度の会話"


@dataclass(frozen=True)
class 台詞の行:
    人物の識別子: 人物の識別子
    人物の名前: str
    場面番号: int
    会話の種類: 会話の種類
    行番号: int
    話者: 話者
    文: str
    識別子: 台詞の識別子


@dataclass(frozen=True)
class 台詞の一覧:
    行List: tuple[台詞の行, ...]


@dataclass(frozen=True)
class 声の指定:
    """ONE.O.NET の /api/voice-exports の要求の本文から text を除いた欄。欄の名前は外の名前のままである。"""

    software: str
    speaker: str
    mode: str | None  # 省くと ONE.O.NET が話者の初めのボイスモードを使う


@dataclass(frozen=True)
class 声の指定の表の項目:
    話者: 話者
    声の指定: 声の指定


@dataclass(frozen=True)
class 声の指定の表:
    項目List: tuple[声の指定の表の項目, ...]
    パス: Path

    def find声の指定(self, 対象: 話者) -> 声の指定 | None:
        for 項目 in self.項目List:
            if 項目.話者 == 対象:
                return 項目.声の指定
        return None


@dataclass(frozen=True)
class 表が無い:
    """声の指定の表のファイルが無い状態。誤りでなく、全部の話者が声の指定の無い話者になる。"""

    パス: Path


@dataclass(frozen=True)
class 作る声:
    識別子: 台詞の識別子
    行: 台詞の行
    声の指定: 声の指定


class 失敗の原因(Enum):
    行 = "行"
    声の指定 = "声の指定"
    ONE_O_NETの全体 = "ONE.O.NETの全体"


@dataclass(frozen=True)
class 頼みの失敗:
    原因: 失敗の原因
    説明: str


@dataclass(frozen=True)
class 声を受け取った:
    wavのバイト列: bytes


class 道具の失敗(Exception):
    """終了コード1で止まる失敗。行ごとに1つの文を持つ。"""

    def __init__(self, 文List: list[str]) -> None:
        super().__init__("\n".join(文List))
        self.文List = 文List
