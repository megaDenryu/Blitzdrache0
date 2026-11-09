import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { コード生成の言語一覧, type コード生成の言語 } from '../編集モデル/コード生成/コード生成.ts'
import type { プレビューの種類 } from '../ページの状態/index.ts'
import { プレビューのタブの行のクラス, プレビューのタブのクラス, プレビューのタブバーのクラス, プレビューの選択の印 } from './style.css.ts'

const 言語の表示名: Readonly<Record<コード生成の言語, string>> = { ts: 'TypeScript', rust: 'Rust', csharp: 'C#', python: 'Python' }

// プレビューのタブバーとは、プレビューの種類(JSON・コード生成)を選ぶタブの行と、種類がコード生成のときだけ出す言語を選ぶタブの行を縦に並べた部品のことである。
// 選ぶのは見せ方だけを変える操作であり、ファイルは送らない。
export class プレビューのタブバー extends DivC {
    private readonly JSONのタブ: 押せるボタン
    private readonly コード生成のタブ: 押せるボタン
    private readonly 言語の行 = div({ class: プレビューのタブの行のクラス })
    private readonly 言語のタブ = new Map<コード生成の言語, 押せるボタン>()

    constructor(操作: 仕様編集の操作係) {
        super({ class: プレビューのタブバーのクラス })
        this.JSONのタブ = this.タブを作る('JSON', () => 操作.プレビューの種類を置く('json'))
        this.コード生成のタブ = this.タブを作る('型定義とクライアントのコード', () => 操作.プレビューの種類を置く('コード生成'))
        for (const 言語 of コード生成の言語一覧) {
            const タブ = this.タブを作る(言語の表示名[言語], () => 操作.プレビューの言語を置く(言語))
            this.言語のタブ.set(言語, タブ)
            this.言語の行.child(タブ)
        }
        this.childs([div({ class: プレビューのタブの行のクラス }).childs([this.JSONのタブ, this.コード生成のタブ]), this.言語の行])
    }

    映す(種類: プレビューの種類, 言語: コード生成の言語): void {
        this.選択を映す(this.JSONのタブ, 種類 === 'json')
        this.選択を映す(this.コード生成のタブ, 種類 === 'コード生成')
        this.言語の行.toggleAttribute('hidden', 種類 !== 'コード生成', '')
        this.言語のタブ.forEach((タブ, 候補) => this.選択を映す(タブ, 候補 === 言語))
    }

    private タブを作る(文: string, 押された: () => void): 押せるボタン {
        return new 押せるボタン(文).addClass(プレビューのタブのクラス).onClick(押された)
    }

    private 選択を映す(タブ: 押せるボタン, 選択中か: boolean): void {
        タブ.toggleAttribute(プレビューの選択の印.attribute, 選択中か, プレビューの選択の印.value.選択中)
    }
}
