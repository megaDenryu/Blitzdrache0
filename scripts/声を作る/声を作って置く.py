"""作る声を1つずつ ONE.O.NET に頼み、受け取った WAV の形を調べ、声のフォルダーへ置く。進み具合を1行ずつ出す。
失敗は原因で分ける(判断10)。行の失敗は次の行へ進む。声の指定の失敗は、同じ声の指定の残りを送らずに数える。ONE.O.NET の全体の失敗は、残りを全部送らずに止まる。
"""

from dataclasses import dataclass

import ONE_O_NETに頼む
import wavの形を調べる
from 声のフォルダー import 声のフォルダー, 置いた結果
from 声の型 import 作る声, 失敗の原因, 声の指定, 声を受け取った, 頼みの失敗


@dataclass(frozen=True)
class 作れなかった行:
    声: 作る声
    原因: str


@dataclass(frozen=True)
class 作った結果:
    作った数: int
    既にあった数: int
    作れなかった行List: tuple[作れなかった行, ...]
    送らなかった数: int
    全体の失敗: str | None


def 作って置く(声List: tuple[作る声, ...], 置き場: 声のフォルダー, 出力: "進み具合の出力") -> 作った結果:
    作った = 既にあった = 送らなかった = 0
    作れなかった: list[作れなかった行] = []
    失敗した声の指定: set[声の指定] = set()
    全体の失敗: str | None = None
    for 番号, 声 in enumerate(声List, start=1):
        if 声.声の指定 in 失敗した声の指定:
            送らなかった += 1
            出力.print行(番号, len(声List), 声, "送らなかった(同じ声の指定が失敗した)")
            continue
        結果 = _1つ作る(声, 置き場)
        if isinstance(結果, 置いた結果):
            if 結果 is 置いた結果.置いた:
                作った += 1
            else:
                既にあった += 1
            出力.print行(番号, len(声List), 声, 結果.value)
            continue
        出力.print行(番号, len(声List), 声, f"失敗: {結果.説明}")
        作れなかった.append(作れなかった行(声=声, 原因=結果.説明))
        if 結果.原因 is 失敗の原因.声の指定:
            失敗した声の指定.add(声.声の指定)
        elif 結果.原因 is 失敗の原因.ONE_O_NETの全体:
            全体の失敗 = 結果.説明
            送らなかった += len(声List) - 番号
            break
    return 作った結果(作った, 既にあった, tuple(作れなかった), 送らなかった, 全体の失敗)


class 進み具合の出力:
    def print行(self, 番号: int, 総数: int, 声: 作る声, 結果: str) -> None:
        print(f"[{番号}/{総数}] {声.識別子} {声.行.話者} {結果}", flush=True)


def _1つ作る(声: 作る声, 置き場: 声のフォルダー) -> 置いた結果 | 頼みの失敗:
    頼んだ結果 = ONE_O_NETに頼む.request声(声.声の指定, 声.行.文)
    if not isinstance(頼んだ結果, 声を受け取った):
        return 頼んだ結果
    形 = wavの形を調べる.parseバイト列(頼んだ結果.wavのバイト列)
    if isinstance(形, wavの形を調べる.受け取れない形):
        return 頼みの失敗(原因=失敗の原因.声の指定, 説明=f"返った WAV が受け取る形でない: {形.理由}(変換するなら _doc/設計/人物定義の書き方.md の9節の ffmpeg を使う)")
    try:
        return 置き場.write声(声.識別子, 頼んだ結果.wavのバイト列)
    except OSError as 失敗:
        return 頼みの失敗(原因=失敗の原因.行, 説明=f"声のファイルを書けない: {失敗}")
