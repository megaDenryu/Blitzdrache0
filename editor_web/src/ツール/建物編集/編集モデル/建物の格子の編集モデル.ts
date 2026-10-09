import type { はめ口の値, 建物の格子, 升目の宣言, 升目の屋根, 升目の座標, 升目の床, 壁の外面の飾り } from '../../../生成/編集資源契約.ts'
import type { 升目の側面 } from './升目の側面.ts'
import { 升目Map } from './升目の表.ts'
import type { 建物の名乗り } from './建物の名乗り.ts'
import { 契約の値から名乗りを読む, 契約の格子を組み立てる } from './建物の格子の往復.ts'
import { 升目を置けない理由を在り処から調べる, 面へ壁を入れられない理由を在り処から調べる, 面へ飾りを付けられない理由を宣言から調べる, type 升目の削除Error, type 升目の配置Error, type 面への壁の追加Error, type 面への飾りの追加Error } from './格子の成り立ちの判定.ts'

// 建物1件の編集の状態。升目の表と建物の名乗りと根の升目を持つ。
// 名乗りを口として貸し、升目の表を私有にするのは、名乗りの書き換えが単独で成り立つのに対して、
// 升目の置き消しが根の升目と一緒でなければ成り立たないためである。
// 置ける・消せるの判定を口として出すのは、拒んだ理由をそのまま画面へ出すためである。
export class 建物の格子の編集モデル {
    private readonly _升目の表 = new 升目Map()

    private constructor(
        private readonly _名乗り: 建物の名乗り,
        private _根の升目: 升目の座標,
    ) {}

    public static from契約の値(格子: 建物の格子): 建物の格子の編集モデル {
        const モデル = new 建物の格子の編集モデル(契約の値から名乗りを読む(格子), 格子.格子.根の升目)
        for (const 宣言 of 格子.格子.升目一覧) モデル._升目の表.宣言を1件預ける(宣言)
        return モデル
    }

    public to契約の値(): 建物の格子 {
        return 契約の格子を組み立てる(this._名乗り, this._根の升目, this._升目の表.昇順に並べる())
    }

    public get 名乗り(): 建物の名乗り {
        return this._名乗り
    }

    public 升目を昇順に並べる(): 升目の宣言[] {
        return this._升目の表.昇順に並べる()
    }

    public find宣言(座標: 升目の座標): 升目の宣言 | undefined {
        return this._升目の表.find宣言(座標)
    }

    public 升目があるか(座標: 升目の座標): boolean {
        return this._升目の表.升目があるか(座標)
    }

    public 升目が1つでもあるか(): boolean {
        return this._升目の表.升目が1つでもあるか()
    }

    public get 根の升目(): 升目の座標 {
        return this._根の升目
    }

    // 根にできるのは格子にある升目だけである。無い升目を指すと、保存の検査が必ず拒む格子になる。
    public set根(座標: 升目の座標): void {
        if (this.升目があるか(座標)) this._根の升目 = 座標
    }

    public 升目を置けない理由を調べる(座標: 升目の座標): 升目の配置Error | undefined {
        return 升目を置けない理由を在り処から調べる(this, 座標)
    }

    public 升目を置く(座標: 升目の座標): void {
        this._升目の表.升目を置く(座標)
    }

    public 升目を消せない理由を調べる(座標: 升目の座標): 升目の削除Error | undefined {
        return this._升目の表.升目を消せない理由を調べる(座標, this._根の升目)
    }

    // 根の升目を消したときは、残った升目のうち最も小さい座標を根にする。根が格子の外を指したままにしない。
    public 升目を消す(座標: 升目の座標): void {
        const 新しい根 = this._升目の表.消した後の格子を見通す(this._根の升目, 座標).根
        if (this._升目の表.升目を消す(座標, this._根の升目)) this._根の升目 = 新しい根
    }

    public 面へ壁を入れられない理由を調べる(座標: 升目の座標, 側面: 升目の側面): 面への壁の追加Error | undefined {
        return 面へ壁を入れられない理由を在り処から調べる(this, 座標, 側面)
    }

    public set側面の値(座標: 升目の座標, 側面: 升目の側面, 値: はめ口の値): void {
        this._升目の表.set側面の値(座標, 側面, 値)
    }

    public 面へ飾りを付けられない理由を調べる(座標: 升目の座標, 側面: 升目の側面): 面への飾りの追加Error | undefined {
        return 面へ飾りを付けられない理由を宣言から調べる(this.find宣言(座標), 側面)
    }

    public set面の飾り(座標: 升目の座標, 側面: 升目の側面, 飾り: 壁の外面の飾り): void {
        this._升目の表.set面の飾り(座標, 側面, 飾り)
    }

    public set床(座標: 升目の座標, 床: 升目の床): void {
        this._升目の表.set床(座標, 床)
    }

    public set屋根(座標: 升目の座標, 屋根: 升目の屋根): void {
        this._升目の表.set屋根(座標, 屋根)
    }
}
