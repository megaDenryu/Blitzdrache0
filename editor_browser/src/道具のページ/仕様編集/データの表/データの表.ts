import { DivC, div, table } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { セルの種類を並べる } from './セルの種類.ts'
import { データの表のクラス, データの表の枠のクラス, スクロールの印 } from './style.css.ts'
import { 表の本体 } from './表の本体.ts'
import { 行の表示と集計の欄 } from './行の表示と集計の欄.ts'
import { 表の見出し部 } from './表の見出し部.ts'

// データの表とは、バリアント1つの行とセルを表にして見せ、セルを編集できる部品のことである。
// カラムのキーか型が変わったときは見出しだけを作り直し、セルは、その列のセルの種類が変わったときだけ作り直す。それ以外は既存のセルへ値を流し込む(入力の途中の文とフォーカスを壊さないため)。
export class データの表 extends DivC {
    private readonly 見出し部 = new 表の見出し部()
    private readonly 本体: 表の本体
    private readonly 表の枠 = div({ class: データの表の枠のクラス })
    private readonly 表示の欄 = new 行の表示と集計の欄(() => this.映し直す?.())
    private 映し直す: (() => void) | undefined
    private 見出しの今 = ''

    constructor(状態: 仕様編集のページの状態, 操作: 仕様編集の操作係) {
        super()
        this.本体 = new 表の本体(状態, 操作)
        this.表の枠.child(table({ class: データの表のクラス }).childs([this.見出し部, this.本体]))
        this.childs([this.表示の欄, this.表の枠])
    }

    映す(
        位置: バリアントの位置,
        バリアント: 仕様バリアント素データ,
        値オブジェクトList: readonly 値オブジェクト素データ[],
        ファイル: 仕様データの素データ,
        横に流すか: boolean,
    ): void {
        this.表の枠.toggleAttribute(スクロールの印.attribute, 横に流すか, スクロールの印.value.流す)
        const 見出し = JSON.stringify(バリアント.columns.map((カラム) => [カラム.key, カラム.type]))
        if (見出し !== this.見出しの今) {
            this.見出しの今 = 見出し
            this.見出し部.作り直す(バリアント.columns)
        }
        this.本体.種類を合わせる(セルの種類を並べる(バリアント.columns, 値オブジェクトList))
        this.映し直す = () => this.本体.映す(位置, バリアント, ファイル, this.表示の欄.映す(位置.シート識別子, バリアント))
        this.映し直す()
    }
}
