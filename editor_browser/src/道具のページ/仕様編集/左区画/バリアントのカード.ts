import { div, DivC, span, SpanC } from 'sengen-ui'
import type { 仕様データの素データ, 仕様シート素データ } from '../../../生成/仕様編集.ts'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { データの表 } from '../データの表/データの表.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 空き場所 } from '../空き場所.ts'
import {
    タグの表示のクラス,
    バリアントのカードのクラス,
    バリアントの見出しのクラス,
    バリアントの見出しの操作のクラス,
} from './style.css.ts'

// バリアントのカードとは、バリアント1つの見出しと表を縦に並べた部品のことである。カードの位置(バリアントの位置)は作ったときから変わらない。
// 見出しにはタグの名前と行を足す操作を出す。バリアントの編集(タグ・カラム・削除)は、次の2つの空き場所へ入れる。
//   見出しの操作の場所: 見出しの右に並べる操作(カラムを足す・バリアントを削除する)
//   カラムの場所: 見出しと表の間に置く、カラムの一覧の編集
export class バリアントのカード extends DivC {
    readonly 見出しの操作の場所 = new 空き場所()
    readonly カラムの場所 = new 空き場所()
    private readonly タグの表示 = new SpanC({ class: タグの表示のクラス })
    private readonly 表: データの表
    private 位置: バリアントの位置 | undefined
    private タグの今 = ''

    constructor(
        状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
        private readonly バリアント位置: number,
    ) {
        super({ class: バリアントのカードのクラス })
        this.表 = new データの表(状態, 操作)
        this.childs([
            div({ class: バリアントの見出しのクラス }).childs([
                span({ text: 'バリアント: ' }).child(this.タグの表示),
                div({ class: バリアントの見出しの操作のクラス }).childs([
                    new 押せるボタン('+ 行').onClick(() => this.行を追加する()),
                    this.見出しの操作の場所,
                ]),
            ]),
            this.カラムの場所,
            this.表,
        ])
    }

    映す(シート: 仕様シート素データ, 文書: 仕様データの素データ, 横に流すか: boolean): void {
        const バリアント = シート.variants[this.バリアント位置]
        this.位置 = { シート識別子: シート.id, バリアント位置: this.バリアント位置 }
        if (バリアント.tag !== this.タグの今) {
            this.タグの今 = バリアント.tag
            this.タグの表示.setTextContent(バリアント.tag)
        }
        this.表.映す(this.位置, バリアント, シート.valueObjects, 文書, 横に流すか)
    }

    private 行を追加する(): void {
        if (this.位置 !== undefined) this.操作.行を追加する(this.位置)
    }
}
