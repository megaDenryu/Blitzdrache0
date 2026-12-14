import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様データの素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import { 値オブジェクトの欄 } from '../文字の欄/値オブジェクトの欄.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 基底型の選択欄 } from './基底型の選択欄.ts'
import { チップの削除のクラス, チップの項目のクラス, 値オブジェクトのチップのクラス } from './style.css.ts'

// 値オブジェクトのチップとは、値オブジェクト1つの編集欄(名前・基底型・列挙の選択肢・削除)を1つにまとめた部品のことである。
// 選択肢の欄は基底型が列挙のときだけ見せる。隠している間も欄は映す(下書きを失わないため)。
export class 値オブジェクトのチップ extends DivC {
    private readonly 名前の欄: 文字の欄
    private readonly 選択肢の欄: 文字の欄
    private readonly 基底型の選択欄: 基底型の選択欄
    private readonly 選択肢の枠 = div({ class: チップの項目のクラス })
    private 変更先: { readonly シート識別子: string; readonly 位置: number } | undefined

    constructor(状態: 仕様編集のページの状態, 操作: 仕様編集の操作係) {
        super({ class: 値オブジェクトのチップのクラス })
        this.名前の欄 = new 文字の欄(状態, '名前')
        this.選択肢の欄 = new 文字の欄(状態, '選択肢A,選択肢B')
        this.基底型の選択欄 = new 基底型の選択欄(操作)
        const 削除のボタン = new 押せるボタン('×').addClass(チップの削除のクラス).setAttribute('aria-label', '値オブジェクトを削除')
        削除のボタン.onClick(() => {
            if (this.変更先 !== undefined) 操作.定義.値オブジェクトを削除する(this.変更先.シート識別子, this.変更先.位置)
        })
        this.childs([
            div({ class: チップの項目のクラス }).child(this.名前の欄),
            div({ class: チップの項目のクラス }).child(this.基底型の選択欄),
            this.選択肢の枠.child(this.選択肢の欄),
            削除のボタン,
        ])
    }

    映す(シート識別子: string, 位置: number, 値オブジェクト: 値オブジェクト素データ, ファイル: 仕様データの素データ): void {
        this.変更先 = { シート識別子, 位置 }
        this.名前の欄.映す(new 値オブジェクトの欄(シート識別子, 位置, '名前'), ファイル)
        this.基底型の選択欄.映す(シート識別子, 位置, 値オブジェクト.baseType)
        this.選択肢の欄.映す(new 値オブジェクトの欄(シート識別子, 位置, '選択肢'), ファイル)
        this.選択肢の枠.toggleAttribute('hidden', 値オブジェクト.baseType !== 'enum', '')
    }
}
