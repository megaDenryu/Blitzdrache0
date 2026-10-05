"""小物の生成スクリプトが共有する組み立て・検査・書き出しの手順。

このモジュールが担当するのは、種ごとに変わらない工程である。引数の読み取り、既定シーンの掃除、部品の追加、
成果物の計測と検査、材質の作成、glbの書き出し、書き出したglbの構造の確認がそれにあたる。
種ごとに変わるのは形の組み方と寸法と色だけであり、それは各スクリプトが持つ。

呼び出し形は本体リポジトリの _doc/設計/Blenderアセット運用.md 「Blenderの実行形」に従う。

    blender.exe --background --factory-startup --python <種のスクリプト>.py -- <出力glbの絶対パス>

原点は接地面の中央に置く。床へ置く小物の配置は接地面を基準に決まるため、原点を体積の中心に置くと
配置側が毎回高さの半分を補正することになる。

部品は互いに食い込ませて組む。接する面をぴったり合わせると、重複頂点の統合が1本の辺へ3枚以上の面を
接続させて非多様体を作るためである。食い込みが残す内部の面は、遠景の小物では絵に出ず、面数も種あたり
数十枚に留まる。多様体性と体積の符号は食い込んだ形でも成り立つため、下の検査はそのまま効く。

テクスチャは持たず、色はベースカラー係数だけで与える。埋め込みPNGはバイト列が実行ごとに揺れるため、
コミットしたglbの差分が絵の変化と対応しなくなる。
"""

import json
import math
import struct
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

面積の下限 = 1.0e-9
寸法の許容差メートル = 1.0e-4
接地面の許容差メートル = 1.0e-6


def 出力パスを取り出す():
    """`--` の後の第1引数を出力先として読む。引数が無ければ既定値を使わずに落とす。"""
    if "--" not in sys.argv:
        raise SystemExit("引数の区切り -- が無い。呼び出し形はモジュール冒頭のとおりである")
    引数一覧 = sys.argv[sys.argv.index("--") + 1:]
    if len(引数一覧) != 1:
        raise SystemExit(f"出力glbの絶対パスを1つだけ渡す必要がある(受け取った引数: {引数一覧})")
    return 引数一覧[0]


def 既定のシーンを空にする():
    """--factory-startup でも既定のCubeとカメラとライトが残るため、名前順で全削除する。"""
    for オブジェクト in sorted(bpy.data.objects, key=lambda 対象: 対象.name):
        bpy.data.objects.remove(オブジェクト, do_unlink=True)


def 直方体を足す(bm, 中心, 寸法, y軸回転ラジアン=0.0):
    """中心と3辺の長さで直方体を1つ足す。回転はY軸(Blenderでは上がZのためZ軸)まわりだけを受ける。"""
    行列 = (
        Matrix.Translation(Vector(中心))
        @ Matrix.Rotation(y軸回転ラジアン, 4, "Z")
        @ Matrix.Diagonal(Vector(寸法)).to_4x4()
    )
    return bmesh.ops.create_cube(bm, size=1.0, matrix=行列)["verts"]


def 円柱を足す(bm, 中心, 半径, 高さ, 分割数, 上半径=None, 傾き軸=None, 傾きラジアン=0.0):
    """中心と半径と高さで円柱(上半径を変えれば円錐台)を1つ足す。軸は既定でZであり、傾きを与えると倒せる。

    蓋は多角形1枚のままにする。三角の扇に割ると蓋の頂点が中心へ集まり、扇の要が細長い三角形になるためである。
    最終段の三角形化は書き出しの直前に作者の側で行うため、多角形のまま持っていても分割の仕方は作者が決められる。
    """
    回転 = Matrix.Rotation(傾きラジアン, 4, 傾き軸) if 傾き軸 is not None else Matrix.Identity(4)
    行列 = Matrix.Translation(Vector(中心)) @ 回転
    return bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=分割数,
        radius1=半径,
        radius2=半径 if 上半径 is None else 上半径,
        depth=高さ,
        matrix=行列,
    )["verts"]


def 多角形の断面を押し出した柱を足す(bm, 断面の点一覧, 押し出し軸, 押し出しの始まり, 押し出しの終わり):
    """押し出し軸に垂直な平面へ描いた多角形を、その軸の向きへ押し出した柱を1つ足す。

    直方体では作れない断面を1つの閉じた立体として組むために使う。戸口を欠いた前壁、頂きへ向かって
    細る妻壁、傾いた屋根板がこれにあたる。同じ形を直方体の積み重ねで作ると、外へ出る面どうしが
    同一平面で重なって奥行き争いの縞が絵に出るため、断面を1枚の多角形で与えて立体を1つにする。

    断面の点は、押し出し軸を除いた2軸の座標をその軸の順で与える。押し出し軸がXならYとZ、YならXとZ、
    ZならXとYである。点の並ぶ向きは揃えなくてよい。面の向きは `整える` が外向きへ計算し直す。
    """
    軸番号 = "XYZ".index(押し出し軸)
    平面の軸番号 = [番号 for 番号 in range(3) if 番号 != 軸番号]

    def 頂点を作る(点, 押し出し座標):
        座標 = [0.0, 0.0, 0.0]
        座標[軸番号] = 押し出し座標
        座標[平面の軸番号[0]] = 点[0]
        座標[平面の軸番号[1]] = 点[1]
        return bm.verts.new(Vector(座標))

    始まり側 = [頂点を作る(点, 押し出しの始まり) for 点 in 断面の点一覧]
    終わり側 = [頂点を作る(点, 押し出しの終わり) for 点 in 断面の点一覧]
    bm.faces.new(始まり側)
    bm.faces.new(list(reversed(終わり側)))
    for 添字 in range(len(断面の点一覧)):
        次の添字 = (添字 + 1) % len(断面の点一覧)
        bm.faces.new((始まり側[添字], 始まり側[次の添字], 終わり側[次の添字], 終わり側[添字]))
    return 始まり側 + 終わり側


def 零以上一未満(種, 添字):
    """種と添字から0以上1未満の小数を決める固定の混合関数。乱数生成器の可変状態を持たないため、
    同じ種と同じ添字からは常に同じ値が出る。これが岩の形の決定性の根拠である。"""
    値 = (種 ^ (添字 * 0x9E3779B97F4A7C15)) & 0xFFFFFFFFFFFFFFFF
    値 = ((値 ^ (値 >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    値 = ((値 ^ (値 >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return ((値 ^ (値 >> 31)) >> 48) / 65536.0


def 岩塊を組む(bm, 分割数, 種, 起伏比率):
    """立方体を格子状に細分してから球へ写し、頂点ごとに決まった量だけ半径を揺らして岩の塊を作る。

    球の素に立方体を使うのは、正20面体からの球が三角形だけになるのに対し、こちらは四角形のまま保てるためである。
    四角形は輪状の辺をたどれるため、後から分割や変形を足すときに構造が予測できる。
    この関数は空のbmeshを受け取る前提であり、岩は部品を1つしか持たない。
    """
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.subdivide_edges(bm, edges=list(bm.edges), cuts=分割数, use_grid_fill=True)
    bm.verts.ensure_lookup_table()
    for 添字, 頂点 in enumerate(bm.verts):
        倍率 = 1.0 - 起伏比率 + 2.0 * 起伏比率 * 零以上一未満(種, 添字)
        頂点.co = 頂点.co.normalized() * (0.5 * 倍率)


def 寸法へ収める(bm, 寸法):
    """メッシュ全体を、宣言した境界箱の3辺にちょうど収まる大きさへ写し、原点を接地面の中央へ置く。

    起伏を持つ形は頂点をずらした後の広がりを設計時に決められないため、最後にこの正規化で実測寸法を確定させる。
    直方体や円柱を組んだ形は寸法が構成から定まるため、この関数を通さない。通すと寸法の取り違えを覆い隠す。
    """
    最小 = [min(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    最大 = [max(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    倍率 = [寸法[軸] / (最大[軸] - 最小[軸]) for 軸 in range(3)]
    bmesh.ops.scale(bm, vec=Vector(倍率), verts=list(bm.verts))
    最小 = [min(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    最大 = [max(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    bmesh.ops.translate(
        bm,
        vec=Vector((-(最小[0] + 最大[0]) / 2.0, -(最小[1] + 最大[1]) / 2.0, -最小[2])),
        verts=list(bm.verts),
    )


def 整える(bm):
    """重複頂点を潰し、面の向きを外向きへ揃える。食い込ませた部品どうしの頂点は離れているため統合されない。"""
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1.0e-5)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))


def 検査する(bm, 期待する寸法):
    """書き出す前に成果物を測る。破れがあれば書き出さずに落とす。返すのは報告用の文字列である。

    見るのは5つである。多様体であること、面積が零に近い面が無いこと、閉じた形として体積が正であること、
    原点が接地面の中央にあること、境界箱の3辺が宣言した実測寸法と一致することである。
    最後の1つが実測スケールの担保であり、これが無いと寸法の取り違えが絵を見るまで分からない。
    """
    bm.verts.ensure_lookup_table()
    bm.edges.ensure_lookup_table()
    bm.faces.ensure_lookup_table()

    非多様体の辺数 = sum(1 for 辺 in bm.edges if not 辺.is_manifold)
    面積が零に近い面数 = sum(1 for 面 in bm.faces if 面.calc_area() < 面積の下限)
    符号付き体積 = bm.calc_volume(signed=True)
    最小 = [min(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    最大 = [max(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    実寸法 = [最大[軸] - 最小[軸] for 軸 in range(3)]

    破れ一覧 = []
    if 非多様体の辺数 != 0:
        破れ一覧.append(f"非多様体の辺が{非多様体の辺数}本ある")
    if 面積が零に近い面数 != 0:
        破れ一覧.append(f"面積が零に近い面が{面積が零に近い面数}枚ある")
    if 符号付き体積 <= 0.0:
        破れ一覧.append(f"符号付き体積が{符号付き体積}で、閉じた形の法線が外を向いていない")
    if abs(最小[2]) > 接地面の許容差メートル:
        破れ一覧.append(f"接地面のZが{最小[2]}で、原点が接地面に無い")
    for 軸, 軸名 in enumerate("XYZ"):
        if abs(実寸法[軸] - 期待する寸法[軸]) > 寸法の許容差メートル:
            破れ一覧.append(f"{軸名}の長さが{実寸法[軸]:.4f}で、宣言した{期待する寸法[軸]}と違う")
    for 軸, 軸名 in enumerate("XY"):
        中心 = (最小[軸] + 最大[軸]) / 2.0
        if abs(中心) > 寸法の許容差メートル:
            破れ一覧.append(f"{軸名}方向の中心が{中心:.4f}で、原点が接地面の中央に無い")
    if 破れ一覧:
        raise SystemExit("形の検査に失敗した: " + " / ".join(破れ一覧))

    四角形でない面数 = sum(1 for 面 in bm.faces if len(面.verts) != 4)
    return (
        f"頂点{len(bm.verts)}・辺{len(bm.edges)}・面{len(bm.faces)}(うち四角形でない面{四角形でない面数})、"
        f"体積{符号付き体積:.6f}立方メートル、"
        f"寸法({実寸法[0]:.3f}, {実寸法[1]:.3f}, {実寸法[2]:.3f})メートル"
    )


def マテリアルを作る(マテリアル名, ベースカラー, 金属度, 粗さ):
    """不透明の標準金属粗さPBR材質を1つ作る。裏表を捨てない設定のままにして片面表示を宣言しない。"""
    材質 = bpy.data.materials.new(マテリアル名)
    材質.use_backface_culling = False
    主ノード = 材質.node_tree.nodes["Principled BSDF"]
    主ノード.inputs["Base Color"].default_value = ベースカラー
    主ノード.inputs["Metallic"].default_value = 金属度
    主ノード.inputs["Roughness"].default_value = 粗さ
    return 材質


def オブジェクトを作る(オブジェクト名, bm, 材質):
    """検査を通した後に三角形化する。三角形化を書き出し器へ任せると分割の仕方を作者が決められない。"""
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    メッシュ = bpy.data.meshes.new(オブジェクト名)
    bm.to_mesh(メッシュ)
    bm.free()
    メッシュ.update()
    メッシュ.materials.append(材質)
    オブジェクト = bpy.data.objects.new(オブジェクト名, メッシュ)
    bpy.context.scene.collection.objects.link(オブジェクト)
    return オブジェクト


def 書き出す(出力パス, UV座標を書き出すか=False):
    """接線を持たせない。法線マップを持たない契約では、接線はローダー側で充填される。

    UV座標はテクスチャを持つ種だけが書き出す。テクスチャが無ければローダーがUVを(0,0)で充填するため、
    持たせても絵は変わらず頂点だけが太る。逆にテクスチャを持つのにUVを書き出さないと、契約検査が
    違反として弾く。

    上方向の軸は書き出し器が吸収する。Blenderは+Zが上、glTFは+Yが上であり、export_yup=True は
    向きの変換を頂点座標へ焼き込んでノード変換を単位行列のまま残す。エンジンのローダーはノード変換を
    読まないため、ノードへ回転が残る書き出しは絵が宣言と食い違う。

    export_image_format="AUTO" は元がPNGの画像をPNGのまま埋め込む。書き出し器は、画像が1枚の
    PNGファイルをそのまま使っているとき元のファイルのバイト列を写すため、この指定が埋め込みの
    再符号化を避ける道になる。
    """
    bpy.ops.export_scene.gltf(
        filepath=出力パス,
        export_format="GLB",
        use_selection=False,
        export_yup=True,
        export_apply=False,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_keep_originals=False,
        export_normals=True,
        export_tangents=False,
        export_texcoords=UV座標を書き出すか,
        export_cameras=False,
        export_lights=False,
        export_animations=False,
        export_skins=False,
        export_morph=False,
        export_extras=False,
        export_attributes=False,
    )


def glbのJSON文書を読む(出力パス):
    """glbの先頭にあるJSONチャンクを読んで辞書として返す。glbは12バイトの見出しの後に、
    長さと種類の8バイトを挟んでJSONの本文が続く並びである。"""
    with open(出力パス, "rb") as ファイル:
        バイト列 = ファイル.read()
    json長, _ = struct.unpack_from("<II", バイト列, 12)
    return json.loads(バイト列[20:20 + json長].decode("utf-8"))


def 書き出しを確かめる(出力パス, 記録名, 期待するマテリアル数=1, 期待するプリミティブ数=1):
    """書き出したglbのJSONを読み、メッシュが1つでノードが変換を持たず、材質の境界が宣言どおり残ったことを確かめる。

    ローダーは先頭メッシュだけを読みノード変換を読まないため、ここに2つ目のメッシュや回転が残ると絵が宣言と食い違う。
    プリミティブ数と材質数を数えるのは、書き出し器が材質スロットごとにプリミティブを分けるためであり、
    ここが宣言と食い違うなら材質の割り当てが意図どおり面へ乗っていない。
    """
    文書 = glbのJSON文書を読む(出力パス)
    メッシュ一覧 = 文書.get("meshes", [])
    ノード一覧 = 文書.get("nodes", [])
    if len(メッシュ一覧) != 1:
        raise SystemExit(f"メッシュが{len(メッシュ一覧)}個ある。ローダーは先頭の1つしか読まない")
    if len(ノード一覧) != 1:
        raise SystemExit(f"ノードが{len(ノード一覧)}個ある。1メッシュ1ノードでなければローダーが配置を作れない")
    変換の鍵一覧 = [鍵 for 鍵 in ("matrix", "rotation", "translation", "scale") if 鍵 in ノード一覧[0]]
    if 変換の鍵一覧:
        raise SystemExit(f"ノードが変換{変換の鍵一覧}を持つ。ローダーはノード変換を読まないため絵が宣言と食い違う")
    マテリアル一覧 = 文書.get("materials", [])
    プリミティブ一覧 = メッシュ一覧[0].get("primitives", [])
    if len(マテリアル一覧) != 期待するマテリアル数:
        raise SystemExit(f"マテリアルが{len(マテリアル一覧)}個ある。宣言した材質は{期待するマテリアル数}個である")
    if len(プリミティブ一覧) != 期待するプリミティブ数:
        raise SystemExit(f"プリミティブが{len(プリミティブ一覧)}個ある。材質スロットの数から{期待するプリミティブ数}個になるはずである")
    材質を持たない添字一覧 = [添字 for 添字, プリミティブ in enumerate(プリミティブ一覧) if "material" not in プリミティブ]
    if 材質を持たない添字一覧:
        raise SystemExit(f"プリミティブ{材質を持たない添字一覧}がマテリアルを宣言していない。既定マテリアルで焼かれて絵が宣言と食い違う")
    print(f"[{記録名}] マテリアル{len(マテリアル一覧)}個・プリミティブ{len(プリミティブ一覧)}個・ノード変換なし")


def 生成する(仕様):
    """1種ぶんの生成をひととおり行う。仕様は`小物仕様`である。"""
    出力パス = 出力パスを取り出す()
    既定のシーンを空にする()
    bm = bmesh.new()
    仕様.形を組む(bm)
    整える(bm)
    報告 = 検査する(bm, 仕様.寸法メートル)
    print(f"[{仕様.記録名}] 三角形化前: {報告}")
    材質 = マテリアルを作る(仕様.マテリアル名, 仕様.ベースカラー, 仕様.金属度, 仕様.粗さ)
    オブジェクト = オブジェクトを作る(仕様.オブジェクト名, bm, 材質)
    print(f"[{仕様.記録名}] 三角形化後: 三角形{len(オブジェクト.data.polygons)}枚・頂点{len(オブジェクト.data.vertices)}個")
    書き出す(出力パス)
    書き出しを確かめる(出力パス, 仕様.記録名)
    print(f"[{仕様.記録名}] 書き出した: {出力パス}")


class 小物仕様:
    """1種の小物を生成するのに要る値の一式。形の組み方だけが関数で、残りは定数である。"""

    def __init__(self, 記録名, オブジェクト名, マテリアル名, 寸法メートル, ベースカラー, 金属度, 粗さ, 形を組む):
        self.記録名 = 記録名
        self.オブジェクト名 = オブジェクト名
        self.マテリアル名 = マテリアル名
        self.寸法メートル = 寸法メートル
        self.ベースカラー = ベースカラー
        self.金属度 = 金属度
        self.粗さ = 粗さ
        self.形を組む = 形を組む


def 度からラジアン(度):
    return math.radians(度)


def 部品を足す(bm, 材質添字, 追加する):
    """1つの部品を組み、その部品が作った面すべてへ材質添字を割り当てる。

    追加した面を戻り値でなく前後の差分で見分けるのは、bmesh.ops の関数が生成した面を戻り値へ入れるとは
    限らず、関数ごとに戻り値の鍵が違うためである。差分なら組み方に依存しない。
    """
    既存の面 = set(bm.faces)
    追加する(bm)
    for 面 in bm.faces:
        if 面 not in 既存の面:
            面.material_index = 材質添字


def 材質割当を検査する(bm, 材質数):
    """全ての面が実在する材質を指し、宣言した材質がすべて1面以上に使われていることを確かめる。

    面を1枚も持たない材質は書き出し器がプリミティブを作らないため、宣言した材質の数と絵に出る材質の数が
    食い違う。範囲外の添字は既定マテリアルへ化けるため、どちらも書き出す前に落とす。
    返すのは材質ごとの面数の一覧であり、部品ごとの検査結果として読ませる。
    """
    面数一覧 = [0] * 材質数
    範囲外の添字一覧 = []
    for 面 in bm.faces:
        if 0 <= 面.material_index < 材質数:
            面数一覧[面.material_index] += 1
        else:
            範囲外の添字一覧.append(面.material_index)

    破れ一覧 = []
    if 範囲外の添字一覧:
        破れ一覧.append(f"材質数{材質数}の範囲外を指す面が{len(範囲外の添字一覧)}枚ある")
    未使用の添字一覧 = [添字 for 添字, 面数 in enumerate(面数一覧) if 面数 == 0]
    if 未使用の添字一覧:
        破れ一覧.append(f"1枚も面を持たない材質の添字が{未使用の添字一覧}である")
    if 破れ一覧:
        raise SystemExit("材質の割り当ての検査に失敗した: " + " / ".join(破れ一覧))
    return 面数一覧


def 複数材質のオブジェクトを作る(オブジェクト名, bm, 材質一覧):
    """検査を通した後に三角形化する。材質の添字は三角形化を越えて面へ残るため、割り当てはこれより前に済ませる。"""
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    メッシュ = bpy.data.meshes.new(オブジェクト名)
    bm.to_mesh(メッシュ)
    bm.free()
    メッシュ.update()
    for 材質 in 材質一覧:
        メッシュ.materials.append(材質)
    オブジェクト = bpy.data.objects.new(オブジェクト名, メッシュ)
    bpy.context.scene.collection.objects.link(オブジェクト)
    return オブジェクト


def 複数材質で生成する(仕様):
    """複数の材質を持つ小物1種ぶんの生成をひととおり行う。仕様は`複数材質の小物仕様`である。"""
    出力パス = 出力パスを取り出す()
    既定のシーンを空にする()
    bm = bmesh.new()
    仕様.形を組む(bm)
    整える(bm)
    報告 = 検査する(bm, 仕様.寸法メートル)
    print(f"[{仕様.記録名}] 三角形化前: {報告}")
    面数一覧 = 材質割当を検査する(bm, len(仕様.材質仕様一覧))
    for 材質仕様, 面数 in zip(仕様.材質仕様一覧, 面数一覧):
        print(f"[{仕様.記録名}] 材質{材質仕様.マテリアル名}: 三角形化前の面{面数}枚")
    材質一覧 = [
        マテリアルを作る(材質仕様.マテリアル名, 材質仕様.ベースカラー, 材質仕様.金属度, 材質仕様.粗さ)
        for 材質仕様 in 仕様.材質仕様一覧
    ]
    オブジェクト = 複数材質のオブジェクトを作る(仕様.オブジェクト名, bm, 材質一覧)
    print(f"[{仕様.記録名}] 三角形化後: 三角形{len(オブジェクト.data.polygons)}枚・頂点{len(オブジェクト.data.vertices)}個")
    書き出す(出力パス)
    書き出しを確かめる(出力パス, 仕様.記録名, len(材質一覧), len(材質一覧))
    print(f"[{仕様.記録名}] 書き出した: {出力パス}")


class 材質仕様:
    """1つの材質に与える値の一式。"""

    def __init__(self, マテリアル名, ベースカラー, 金属度, 粗さ):
        self.マテリアル名 = マテリアル名
        self.ベースカラー = ベースカラー
        self.金属度 = 金属度
        self.粗さ = 粗さ


class 複数材質の小物仕様:
    """複数の材質を持つ1種の小物を生成するのに要る値の一式。材質の並び順がそのまま材質スロットの番号になる。"""

    def __init__(self, 記録名, オブジェクト名, 寸法メートル, 材質仕様一覧, 形を組む):
        self.記録名 = 記録名
        self.オブジェクト名 = オブジェクト名
        self.寸法メートル = 寸法メートル
        self.材質仕様一覧 = 材質仕様一覧
        self.形を組む = 形を組む
