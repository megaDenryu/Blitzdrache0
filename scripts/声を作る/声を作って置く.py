"""作る声を1つずつ ONE.O.NET に頼み、受け取った WAV の形を調べ、声のフォルダーへ置く。進み具合を1行ずつ出す。
ONE.O.NET に頼む知識(健康の確認・失敗の原因による分け方)は、この部品が持つ。入口は結果を受けて出力するだけである。
失敗は原因で分ける(判断10)。行の失敗は次の行へ進む。声の指定の失敗は、同じ声の指定の残りを送らずに数える。ONE.O.NET の全体の失敗は、残りを全部送らずに止まる。
"""

from typing import assert_never

import ONE_O_NETに頼む
import wavの形を調べる
from 作った結果 import 作った結果, 作れなかった行
from 声のフォルダー import 声のフォルダー, 置いた結果
from 声の型 import 作る声, 失敗の原因, 声の依頼Error, 声の指定, 声を受け取った
from 過不足の一覧を出す import print進み具合の行


def 作って置く(声List: tuple[作る声, ...], 置き場: 声のフォルダー) -> 作った結果:
    """作る声が無ければ、ONE.O.NET に触らずに空の結果を返す。"""
    if not 声List:
        return 作った結果(作った数=0, 既にあった数=0, 作れなかった行List=(), 送らなかった数=0, 全体の失敗=None)
    健康の失敗 = ONE_O_NETに頼む.check健康()
    if 健康の失敗 is not None:
        return 作った結果(作った数=0, 既にあった数=0, 作れなかった行List=(), 送らなかった数=len(声List), 全体の失敗=健康の失敗.説明)
    return _順に頼む(声List, 置き場)


def _順に頼む(声List: tuple[作る声, ...], 置き場: 声のフォルダー) -> 作った結果:
    作った = 既にあった = 送らなかった = 0
    作れなかった: list[作れなかった行] = []
    失敗した声の指定: set[声の指定] = set()
    全体の失敗: str | None = None
    for 番号, 声 in enumerate(声List, start=1):
        if 声.声の指定 in 失敗した声の指定:
            送らなかった += 1
            print進み具合の行(番号=番号, 総数=len(声List), 声=声, 結果="送らなかった(同じ声の指定が失敗した)")
            continue
        結果 = _1つ作る(声, 置き場)
        if isinstance(結果, 置いた結果):
            if 結果 is 置いた結果.置いた:
                作った += 1
            else:
                既にあった += 1
            print進み具合の行(番号=番号, 総数=len(声List), 声=声, 結果=結果.value)
            continue
        print進み具合の行(番号=番号, 総数=len(声List), 声=声, 結果=f"失敗: {結果.説明}")
        作れなかった.append(作れなかった行(声=声, 原因の文=結果.説明))
        match 結果.原因:
            case 失敗の原因.行:
                pass
            case 失敗の原因.声の指定:
                失敗した声の指定.add(声.声の指定)
            case 失敗の原因.ONE_O_NETの全体:
                全体の失敗 = 結果.説明
                送らなかった += len(声List) - 番号
                break
            case _ as 未知の原因:
                assert_never(未知の原因)
    return 作った結果(
        作った数=作った,
        既にあった数=既にあった,
        作れなかった行List=tuple(作れなかった),
        送らなかった数=送らなかった,
        全体の失敗=全体の失敗,
    )


def _1つ作る(声: 作る声, 置き場: 声のフォルダー) -> 置いた結果 | 声の依頼Error:
    頼んだ結果 = ONE_O_NETに頼む.request声(声.声の指定, 声.行.文)
    if not isinstance(頼んだ結果, 声を受け取った):
        return 頼んだ結果
    形 = wavの形を調べる.parseバイト列(頼んだ結果.wavのバイト列)
    if isinstance(形, wavの形を調べる.受け取れない形):
        return 声の依頼Error(原因=失敗の原因.声の指定, 説明=f"返った WAV が受け取る形でない: {形.理由}(変換するなら _doc/設計/人物定義の書き方.md の9節の ffmpeg を使う)")
    try:
        return 置き場.write声(声.識別子, 頼んだ結果.wavのバイト列)
    except OSError as 失敗:
        return 声の依頼Error(原因=失敗の原因.行, 説明=f"声のファイルを書けない: {失敗}")
