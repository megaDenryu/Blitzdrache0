import { div, DivC, span } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 空き場所 } from '../空き場所.ts'
import { バリアントのカード列 } from './バリアントのカード列.ts'
import { 共用体名と説明の欄 } from './共用体名と説明の欄.ts'
import { 左区画のクラス, 左区画の中身のクラス, 左区画の操作のクラス, 左区画の見出しのクラス } from './style.css.ts'

// 左区画とは、選んでいるシートの定義(判別共用体名・説明・バリアントのカード)を縦に並べた区画のことである。移植元の左の区画に当たる。
// 次の2つの空き場所へ、バリアントを足す操作と値オブジェクトの一覧を入れる。
//   バリアント追加の場所: 見出しの右の、横スクロールの切り替えの隣
//   値オブジェクト一覧の場所: 共用体名と説明の下、バリアントのカードの上
export class 左区画 extends DivC {
    readonly バリアント追加の場所 = new 空き場所()
    readonly 値オブジェクト一覧の場所 = new 空き場所()
    private readonly 横スクロールのボタン = new 押せるボタン('')
    private readonly 共用体名と説明: 共用体名と説明の欄
    private readonly カード列: バリアントのカード列

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        操作: 仕様編集の操作係,
    ) {
        super({ class: 左区画のクラス })
        this.共用体名と説明 = new 共用体名と説明の欄(状態)
        this.カード列 = new バリアントのカード列(状態, 操作)
        this.横スクロールのボタン.onClick(() => 操作.横スクロールを切り替える())
        this.childs([
            div({ class: 左区画の見出しのクラス }).childs([
                span({ text: '仕様定義とデータの表' }),
                div({ class: 左区画の操作のクラス }).childs([this.横スクロールのボタン, this.バリアント追加の場所]),
            ]),
            div({ class: 左区画の中身のクラス }).childs([this.共用体名と説明, this.値オブジェクト一覧の場所, this.カード列]),
        ])
    }

    映す(ファイル: 仕様データの素データ): void {
        const シート = this.状態.選んでいるシート()
        if (シート === undefined) return
        const 横に流すか = this.状態.見せ方.横スクロールが有効か()
        this.横スクロールのボタン.setTextContent(`横スクロール: ${横に流すか ? 'ON' : 'OFF'}`)
        this.共用体名と説明.映す(シート, ファイル)
        this.カード列.映す(シート, ファイル, 横に流すか)
    }
}
