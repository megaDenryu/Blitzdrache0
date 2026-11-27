"""書き捨て(足場)。Rust の example(座標の比べ足場)が出した図形の JSON(三角形と頂点の色)を PNG にする。

使い方: python 図形の絵足場.py <rust_図形.json> <出力先フォルダー>
1器官につき1枚、<出力先>/図形_<名前>.png を書く。標準ライブラリだけを使う。
頂点の色は egui の乗算済みの色(0〜255)である。羊皮紙色の地の上に、乗算済みの色の重ね合わせで三角形を順に描く。
"""

import json
import math
import os
import struct
import sys
import zlib

倍率 = 2.0  # 点あたりの画素数。Rust の側が曲線を分けた倍率と同じにする
余白 = 16
地の色 = (244, 236, 214)


def png書く(場所, 幅, 高さ, 画素):
    def 塊(種類, 中身):
        本体 = 種類 + 中身
        return struct.pack(">I", len(中身)) + 本体 + struct.pack(">I", zlib.crc32(本体) & 0xFFFFFFFF)

    行list = []
    for y in range(高さ):
        行list.append(b"\x00" + bytes(画素[y * 幅 * 3:(y + 1) * 幅 * 3]))
    データ = zlib.compress(b"".join(行list), 6)
    with open(場所, "wb") as ファイル:
        ファイル.write(b"\x89PNG\r\n\x1a\n" + 塊(b"IHDR", struct.pack(">IIBBBBB", 幅, 高さ, 8, 2, 0, 0, 0)) + 塊(b"IDAT", データ) + 塊(b"IEND", b""))


def 三角形を描く(画素, 幅, 高さ, 頂点3つ):
    (x0, y0, c0), (x1, y1, c1), (x2, y2, c2) = 頂点3つ
    面積 = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
    if abs(面積) < 1e-12:
        return
    左 = max(0, int(math.floor(min(x0, x1, x2))))
    右 = min(幅 - 1, int(math.ceil(max(x0, x1, x2))))
    上 = max(0, int(math.floor(min(y0, y1, y2))))
    下 = min(高さ - 1, int(math.ceil(max(y0, y1, y2))))
    for y in range(上, 下 + 1):
        py = y + 0.5
        for x in range(左, 右 + 1):
            px = x + 0.5
            w0 = ((x1 - px) * (y2 - py) - (x2 - px) * (y1 - py)) / 面積
            w1 = ((x2 - px) * (y0 - py) - (x0 - px) * (y2 - py)) / 面積
            w2 = 1.0 - w0 - w1
            if w0 < -1e-9 or w1 < -1e-9 or w2 < -1e-9:
                continue
            赤 = w0 * c0[0] + w1 * c1[0] + w2 * c2[0]
            緑 = w0 * c0[1] + w1 * c1[1] + w2 * c2[1]
            青 = w0 * c0[2] + w1 * c1[2] + w2 * c2[2]
            不透明 = (w0 * c0[3] + w1 * c1[3] + w2 * c2[3]) / 255.0
            番地 = (y * 幅 + x) * 3
            画素[番地] = min(255, int(赤 + 画素[番地] * (1.0 - 不透明) + 0.5))
            画素[番地 + 1] = min(255, int(緑 + 画素[番地 + 1] * (1.0 - 不透明) + 0.5))
            画素[番地 + 2] = min(255, int(青 + 画素[番地 + 2] * (1.0 - 不透明) + 0.5))


def 器官を絵にする(器官, 出力先):
    頂点list = 器官["頂点"]
    添字list = 器官["添字"]
    if not 頂点list:
        print(f"{器官['名前']}: 三角形が無い")
        return
    左 = min(v[0] for v in 頂点list) * 倍率 - 余白
    上 = min(v[1] for v in 頂点list) * 倍率 - 余白
    右 = max(v[0] for v in 頂点list) * 倍率 + 余白
    下 = max(v[1] for v in 頂点list) * 倍率 + 余白
    幅 = int(math.ceil(右 - 左))
    高さ = int(math.ceil(下 - 上))
    画素 = bytearray(bytes(地の色) * (幅 * 高さ))
    変えた = [(v[0] * 倍率 - 左, v[1] * 倍率 - 上, (v[2], v[3], v[4], v[5])) for v in 頂点list]
    for 番号 in range(0, len(添字list) - 2, 3):
        三角形を描く(画素, 幅, 高さ, [変えた[int(添字list[番号])], 変えた[int(添字list[番号 + 1])], 変えた[int(添字list[番号 + 2])]])
    場所 = os.path.join(出力先, f"図形_{器官['名前']}.png")
    png書く(場所, 幅, 高さ, 画素)
    print(f"{器官['名前']}: {len(添字list) // 3}三角形 -> {場所}")


def main():
    if len(sys.argv) != 3:
        print("使い方: python 図形の絵足場.py <rust_図形.json> <出力先フォルダー>")
        sys.exit(1)
    os.makedirs(sys.argv[2], exist_ok=True)
    with open(sys.argv[1], encoding="utf-8") as ファイル:
        器官list = json.load(ファイル)
    for 器官 in 器官list:
        器官を絵にする(器官, sys.argv[2])


main()
