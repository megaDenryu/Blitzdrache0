import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import type { 編集の操作係 } from './編集の操作係.ts'

// ページと入力欄で扱ったキーを優先するため、ファイルタブのショートカットキーは window への伝播で受ける。
export class ファイルタブのショートカットキー {
    constructor(
        private readonly モデル: シェルのモデル,
        private readonly 操作係: 編集の操作係,
    ) {
        window.addEventListener('keydown', (キー) => this.受ける(キー))
    }

    private 受ける(キー: KeyboardEvent): void {
        if (キー.defaultPrevented || キー.isComposing || キー.keyCode === 229) return
        if (!キー.ctrlKey || キー.altKey || キー.metaKey || this.モデル.タブ.選んでいるタブ() === null) return
        const 文字 = キー.key.toLowerCase()
        const 保存か = 文字 === 's' && !キー.shiftKey
        const 取り消しか = 文字 === 'z' && !キー.shiftKey
        const やり直しか = (文字 === 'y' && !キー.shiftKey) || (文字 === 'z' && キー.shiftKey)
        if (!保存か && !取り消しか && !やり直しか) return
        const 場所 = キー.target
        const 入力欄か = 場所 instanceof HTMLElement && (場所.isContentEditable || 場所.closest('input, textarea, select, [role="textbox"]') !== null)
        if (入力欄か && !保存か) return
        キー.preventDefault()
        if (キー.repeat) return
        // 保存ボタンを押したときと同じく、入力欄の blur で下書きを確定してから保存する。
        if (入力欄か) 場所.blur()
        if (保存か) void this.操作係.保存する()
        else if (取り消しか) void this.操作係.取り消す()
        else void this.操作係.やり直す()
    }
}
