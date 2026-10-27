import { DivC, table } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { セルの種類を並べる } from './セルの種類.ts'
import { データの表のクラス, データの表の枠のクラス, スクロールの印 } from './style.css.ts'
import { 表の本体 } from './表の本体.ts'
import { 表の見出し部 } from './表の見出し部.ts'

// データの表とは、バリアント1つの行とセルを表にして見せ、セルを編集できる部品のことである。
// 構造(カラムのキーと型・セルの作り分け)が変わったときだけ見出しと行を作り直し、それ以外は既存のセルへ値を流し込む(入力の途中の文とフォーカスを壊さないため)。
export class データの表 extends DivC {
    private readonly 見出し部 = new 表の見出し部()
    private readonly 本体: 表の本体
    private 構造の今 = ''

    constructor(状態: 仕様編集のページの状態, 操作: 仕様編集の操作係) {
        super({ class: データの表の枠のクラス })
        this.本体 = new 表の本体(状態, 操作)
        this.child(table({ class: データの表のクラス }).childs([this.見出し部, this.本体]))
    }

    映す(
        位置: バリアントの位置,
        バリアント: 仕様バリアント素データ,
        値オブジェクトList: readonly 値オブジェクト素データ[],
        文書: 仕様データの素データ,
        横に流すか: boolean,
    ): void {
        this.toggleAttribute(スクロールの印.attribute, 横に流すか, スクロールの印.value.流す)
        const 種類List = セルの種類を並べる(バリアント.columns, 値オブジェクトList)
        const 構造 = JSON.stringify([バリアント.columns.map((カラム) => [カラム.key, カラム.type]), 種類List])
        if (構造 !== this.構造の今) {
            this.構造の今 = 構造
            this.見出し部.作り直す(バリアント.columns)
            this.本体.作り直す(種類List)
        }
        this.本体.映す(位置, バリアント, 文書)
    }
}
