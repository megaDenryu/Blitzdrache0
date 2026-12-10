"""ONE.O.NET(音声ソフトを HTTP で使えるようにするアプリ)に声を頼む。HTTP の応答を、声を受け取ったか、判断10の3つの原因のどれかの失敗へ読み替える。
HTTP の形は .claude/GlobalAI/skills/音声素材を生成する.md の節「ネイティブ版(ONE.O.NET)で書き出す」と、ONE.O.NET の設計(AIから操作する入口)の判断6・判断7にある。
要求は1つずつ順に送る。応答の WAV は検査せず、そのまま返す(検査は wavの形を調べる)。
"""

import base64
import binascii
import json
import urllib.error
import urllib.request

from 声の型 import 失敗の原因, 声の指定, 声を受け取った, 声の依頼Error

ONE_O_NETの場所 = "http://localhost:7601"
健康確認の時間切れ秒 = 10
声を頼む時間切れ秒 = 300  # 2000文字はおよそ4分の音声になる。測っていないので長めにし、時間切れの後に送り直さない
文の上限 = 2000  # ONE.O.NET(C#)の string.Length で数えた文字数


def count文字数(文: str) -> int:
    """C# の string.Length と同じく、UTF-16 の単位で数える。補助面の文字は2と数える。"""
    return len(文.encode("utf-16-le")) // 2


def check健康() -> 声の依頼Error | None:
    """GET /api/health を呼び、返った `アプリ` が ONE.O.NET であることを確かめる。"""
    宛先 = ONE_O_NETの場所 + "/api/health"
    try:
        with urllib.request.urlopen(宛先, timeout=健康確認の時間切れ秒) as 応答:
            本文 = _jsonとして読む(応答.read())
    except (urllib.error.URLError, OSError) as 失敗:
        return _全体の失敗(f"ONE.O.NET につながらない({宛先}): {失敗}")
    アプリ = 本文.get("アプリ") if isinstance(本文, dict) else None
    if アプリ != "ONE.O.NET":
        return _全体の失敗(f"{宛先} の「アプリ」が ONE.O.NET でない: {アプリ!r}")
    return None


def request声(指定: 声の指定, 文: str) -> 声を受け取った | 声の依頼Error:
    """POST /api/voice-exports で声を1つ頼む。"""
    if count文字数(文) > 文の上限:
        return 声の依頼Error(原因=失敗の原因.行, 説明=f"文が{文の上限}文字を超える({count文字数(文)}文字)ので送らなかった")
    要求 = urllib.request.Request(
        ONE_O_NETの場所 + "/api/voice-exports",
        data=json.dumps(_要求の本文(指定, 文), ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type": "application/json; charset=utf-8"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(要求, timeout=声を頼む時間切れ秒) as 応答:
            return _成功の応答を読み替える(応答.status, 応答.read())
    except urllib.error.HTTPError as 失敗の応答:
        return _失敗の応答を読み替える(失敗の応答.code, 失敗の応答.read())
    except (urllib.error.URLError, OSError) as 失敗:
        return _全体の失敗(f"ONE.O.NET に頼めない(つながらないか時間切れ): {失敗}")


def _要求の本文(指定: 声の指定, 文: str) -> dict[str, str]:
    本文 = {"software": 指定.software, "speaker": 指定.speaker, "text": 文}
    if 指定.mode is not None:
        本文["mode"] = 指定.mode
    return 本文


def _全体の失敗(説明: str) -> 声の依頼Error:
    return 声の依頼Error(原因=失敗の原因.ONE_O_NETの全体, 説明=説明)


def _jsonとして読む(バイト列: bytes) -> object:
    try:
        return json.loads(バイト列.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return None


def _成功の応答を読み替える(状態コード: int, バイト列: bytes) -> 声を受け取った | 声の依頼Error:
    本文 = _jsonとして読む(バイト列)
    if 状態コード != 200 or not isinstance(本文, dict) or 本文.get("成功") is not True:
        return _全体の失敗(f"ONE.O.NET の応答の形が読めない(状態コード{状態コード})")
    音声 = 本文.get("音声")
    if not isinstance(音声, str):
        return _全体の失敗("ONE.O.NET の成功の応答に「音声」が無い")
    try:
        return 声を受け取った(wavのバイト列=base64.b64decode(音声, validate=True))
    except (binascii.Error, ValueError) as 失敗:
        return 声の依頼Error(原因=失敗の原因.行, 説明=f"音声を base64 として復号できない: {失敗}")


def _失敗の応答を読み替える(状態コード: int, バイト列: bytes) -> 声の依頼Error:
    本文 = _jsonとして読む(バイト列)
    if not isinstance(本文, dict):  # 状態コードによらず、形の読めない応答は ONE.O.NET の全体の失敗として止まる(判断10)
        return _全体の失敗(f"ONE.O.NET の失敗の応答の本文が JSON のオブジェクトとして読めない(状態コード{状態コード}): {バイト列[:200]!r}")
    原因 = _状態コードの原因(状態コード)
    説明 = _失敗の文(本文)
    if 原因 is None:  # 表に無い状態コードは、全体の失敗として止まる
        return _全体の失敗(f"ONE.O.NET が想定外の状態コード{状態コード}を返した: {説明}")
    return 声の依頼Error(原因=原因, 説明=f"状態コード{状態コード}: {説明}")


def _状態コードの原因(状態コード: int) -> 失敗の原因 | None:
    if 状態コード in (400, 502):
        return 失敗の原因.行
    if 状態コード in (404, 409):
        return 失敗の原因.声の指定
    if 状態コード == 503:
        return 失敗の原因.ONE_O_NETの全体
    return None


def _失敗の文(本文: dict[object, object]) -> str:
    """`種類`・`知らせ`(文と番号)か `説明`・`次にすること`・選べる名前を、そのまま並べる。"""
    部分List: list[str] = []
    for 鍵 in ("種類", "説明"):
        if isinstance(本文.get(鍵), str):
            部分List.append(f"{鍵}: {本文[鍵]}")
    知らせ = 本文.get("知らせ")
    if isinstance(知らせ, list):
        for 通知 in 知らせ:
            if isinstance(通知, dict):
                部分List.append(f"知らせ: {通知.get('文')}({通知.get('番号')})")
    for 鍵 in ("次にすること", "ある音声ソフト", "いる話者", "あるボイスモード"):
        if 鍵 in 本文:
            部分List.append(f"{鍵}: {本文[鍵]}")
    return " / ".join(部分List) if 部分List else "失敗の理由が応答に無い"
