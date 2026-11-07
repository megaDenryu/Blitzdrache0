import { div, DivC, span } from 'sengen-ui'
import type { 仕様データの素データ, 仕様シート素データ } from '../../../生成/仕様編集.ts'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { カラムの一覧 } from '../カラムの編集/カラムの一覧.ts'
import { データの表 } from '../データの表/データの表.ts'
import { バリアントタグの欄 } from '../文字の欄/バリアントタグの欄.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 空き場所 } from '../空き場所.ts'
import { タグの枠のクラス, バリアントのカードのクラス, バリアントの見出しのクラス, バリアントの見出しの操作のクラス } from './style.css.ts'

// バリアントのカードとは、バリアント1つの見出し(タグの欄・カラムを足す・行を足す・バリアントを削除する)とカラムの一覧と表を縦に並べた部品のことである。カードの位置(バリアントの位置)は作ったときから変わらない。
// バリアントが1つしか無いときは削除できない(編集モデルが最後の1つを消さないため)。
export class バリアントのカード extends DivC {
    readonly 見出しの操作の場所 = new 空き場所().addClass(バリアントの見出しの操作のクラス)
    readonly カラムの場所 = new 空き場所()
    private readonly タグの欄: 文字の欄
    private readonly カラム一覧: カラムの一覧
    private readonly 削除のボタン = new 押せるボタン('バリアントを削除')
    private readonly 表: データの表
    private 位置: バリアントの位置 | undefined

    constructor(
        状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
        private readonly バリアント位置: number,
    ) {
        super({ class: バリアントのカードのクラス })
        this.タグの欄 = new 文字の欄(状態, 'タグ')
        this.カラム一覧 = new カラムの一覧(状態, 操作)
        this.表 = new データの表(状態, 操作)
        this.削除のボタン.onClick(() => this.位置があれば((位置) => 操作.定義.バリアントを削除する(位置)))
        this.見出しの操作の場所.childs([new 押せるボタン('+ カラム').onClick(() => this.位置があれば((位置) => 操作.定義.カラムを追加する(位置))), this.削除のボタン])
        this.カラムの場所.child(this.カラム一覧)
        this.childs([
            div({ class: バリアントの見出しのクラス }).childs([
                div({ class: タグの枠のクラス }).childs([span({ text: 'バリアント: ' }), this.タグの欄]),
                div({ class: バリアントの見出しの操作のクラス }).childs([new 押せるボタン('+ 行').onClick(() => this.行を追加する()), this.見出しの操作の場所]),
            ]),
            this.カラムの場所,
            this.表,
        ])
    }

    映す(シート: 仕様シート素データ, ファイル: 仕様データの素データ, 横に流すか: boolean): void {
        const バリアント = シート.variants[this.バリアント位置]
        const 位置 = { シート識別子: シート.id, バリアント位置: this.バリアント位置 }
        this.位置 = 位置
        this.タグの欄.映す(new バリアントタグの欄(位置), ファイル)
        this.削除のボタン.使えるかを設定する(シート.variants.length > 1)
        this.カラム一覧.映す(位置, バリアント, シート.valueObjects, ファイル)
        this.表.映す(位置, バリアント, シート.valueObjects, ファイル, 横に流すか)
    }

    private 行を追加する(): void {
        this.位置があれば((位置) => this.操作.行を追加する(位置))
    }

    private 位置があれば(操作: (位置: バリアントの位置) => void): void {
        if (this.位置 !== undefined) 操作(this.位置)
    }
}
