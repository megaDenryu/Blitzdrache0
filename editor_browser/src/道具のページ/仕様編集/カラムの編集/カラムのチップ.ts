import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様カラム素データ, 仕様データの素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import { カラムの欄 } from '../文字の欄/カラムの欄.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { カラム型の選択欄 } from './カラム型の選択欄.ts'
import { カラムのチップのクラス, チップの削除のクラス, チップの項目のクラス } from './style.css.ts'

// カラムのチップとは、カラム1本の編集欄(キー・型・自動IDの接頭辞・列挙の選択肢・削除)を1つにまとめた部品のことである。
// 接頭辞の欄は型が自動IDのときだけ、選択肢の欄は型が列挙のときだけ見せる。隠している間も欄は映す(下書きを失わないため)。
export class カラムのチップ extends DivC {
    private readonly キーの欄: 文字の欄
    private readonly 接頭辞の欄: 文字の欄
    private readonly 選択肢の欄: 文字の欄
    private readonly 型の選択欄: カラム型の選択欄
    private readonly 接頭辞の枠 = div({ class: チップの項目のクラス })
    private readonly 選択肢の枠 = div({ class: チップの項目のクラス })
    private 変更先: { readonly 位置: バリアントの位置; readonly カラム位置: number } | undefined

    constructor(状態: 仕様編集のページの状態, 操作: 仕様編集の操作係) {
        super({ class: カラムのチップのクラス })
        this.キーの欄 = new 文字の欄(状態, 'キー')
        this.接頭辞の欄 = new 文字の欄(状態, 'No.(既定)')
        this.選択肢の欄 = new 文字の欄(状態, '選択肢A,選択肢B')
        this.型の選択欄 = new カラム型の選択欄(操作)
        const 削除のボタン = new 押せるボタン('×').addClass(チップの削除のクラス).setAttribute('aria-label', 'カラムを削除')
        削除のボタン.onClick(() => {
            if (this.変更先 !== undefined) 操作.定義.カラムを削除する(this.変更先.位置, this.変更先.カラム位置)
        })
        this.childs([
            div({ class: チップの項目のクラス }).child(this.キーの欄),
            div({ class: チップの項目のクラス }).child(this.型の選択欄),
            this.接頭辞の枠.child(this.接頭辞の欄),
            this.選択肢の枠.child(this.選択肢の欄),
            削除のボタン,
        ])
    }

    映す(位置: バリアントの位置, カラム位置: number, カラム: 仕様カラム素データ, 値オブジェクト: readonly 値オブジェクト素データ[], ファイル: 仕様データの素データ): void {
        this.変更先 = { 位置, カラム位置 }
        this.キーの欄.映す(new カラムの欄(位置, カラム位置, 'キー'), ファイル)
        this.型の選択欄.映す(位置, カラム位置, カラム.type, 値オブジェクト)
        this.接頭辞の欄.映す(new カラムの欄(位置, カラム位置, '接頭辞'), ファイル)
        this.選択肢の欄.映す(new カラムの欄(位置, カラム位置, '選択肢'), ファイル)
        this.接頭辞の枠.toggleAttribute('hidden', カラム.type !== 'autoid', '')
        this.選択肢の枠.toggleAttribute('hidden', カラム.type !== 'enum', '')
    }
}
