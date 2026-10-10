import { describe, it } from 'node:test'
import assert from 'node:assert/strict'
import { 楽曲編集キーボード入力を配線する } from './キーボード配線.ts'
import { 楽曲編集UI状態 } from './楽曲編集UI状態.ts'

describe('楽曲編集キーボード配線', () => {
    it('Ctrl+Zで取り消しが呼ばれAltで進行の外モードがトグルすること', () => {
        const UI状態 = new 楽曲編集UI状態()
        let 取り消し回数 = 0
        let 同期回数 = 0
        let 再生切り替え回数 = 0
        const 演奏 = { 再生と停止を切り替える: () => { 再生切り替え回数++ } }

        const 操作 = {
            直前の操作を取り消す: () => {
                取り消し回数++
                return true
            },
        } as unknown as Parameters<typeof 楽曲編集キーボード入力を配線する>[1]

        // 登録された処理を変数でなく入れ物のプロパティに持つのは、型の絞り込みが閉包からの代入を追えず null のままと推論するためである。
        const 登録: { 処理: ((e: KeyboardEvent) => void) | null } = { 処理: null }
        const キーを送る = (事象: KeyboardEvent): void => {
            const 処理 = 登録.処理
            assert.ok(処理 !== null, 'リスナーが登録されていること')
            処理(事象)
        }
        const originalWindow = globalThis.window
        const originalDocument = globalThis.document

        const mockWindow = {
            addEventListener: (_type: string, listener: (e: KeyboardEvent) => void) => {
                登録.処理 = listener
            },
            removeEventListener: () => {
                登録.処理 = null
            },
        }
        const mockDocument = { activeElement: null } as unknown as Document

        globalThis.window = mockWindow as unknown as Window & typeof globalThis
        globalThis.document = mockDocument

        const 解除 = 楽曲編集キーボード入力を配線する(UI状態, 操作, () => { 同期回数++ }, 演奏)
        assert.ok(登録.処理 !== null, 'リスナーが登録されること')

        // Ctrl+Z を送る
        let prevented = false
        キーを送る({
            ctrlKey: true,
            metaKey: false,
            key: 'z',
            preventDefault: () => { prevented = true },
        } as unknown as KeyboardEvent)

        assert.strictEqual(取り消し回数, 1, '取り消しが呼ばれること')
        assert.strictEqual(prevented, true, 'preventDefaultが呼ばれること')

        // Alt を送る
        assert.strictEqual(UI状態.進行の外モードか, false)
        キーを送る({
            ctrlKey: false,
            metaKey: false,
            key: 'Alt',
            repeat: false,
            preventDefault: () => {},
        } as unknown as KeyboardEvent)

        assert.strictEqual(UI状態.進行の外モードか, true, '進行の外モードがtrueに反転すること')
        assert.strictEqual(同期回数, 1, '同期が呼ばれること')

        // 入力欄にフォーカスがあるときは無視されること
        globalThis.document = { activeElement: { tagName: 'INPUT' } } as unknown as Document
        キーを送る({
            ctrlKey: true,
            metaKey: false,
            key: 'z',
            preventDefault: () => {},
        } as unknown as KeyboardEvent)
        assert.strictEqual(取り消し回数, 1, '入力欄フォーカス中は取り消しが走らないこと')

        キーを送る({
            ctrlKey: false,
            metaKey: false,
            key: 'Alt',
            repeat: false,
            preventDefault: () => {},
        } as unknown as KeyboardEvent)
        assert.strictEqual(UI状態.進行の外モードか, true, '入力欄フォーカス中はAltも無視されること')

        // 鍵盤の空白は再生と停止を切り替える。押せる部品の上では「押す」の意味になるため切り替えない。
        const 空白を送る = (届いた先: unknown): void => {
            キーを送る({
                code: 'Space', key: ' ', ctrlKey: false, metaKey: false,
                target: 届いた先, preventDefault: () => {},
            } as unknown as KeyboardEvent)
        }
        globalThis.document = { activeElement: null } as unknown as Document
        空白を送る(null)
        assert.strictEqual(再生切り替え回数, 1, '空白で再生と停止が切り替わること')
        空白を送る({ tagName: 'BUTTON' })
        assert.strictEqual(再生切り替え回数, 1, 'ボタンの上の空白では切り替わらないこと')
        globalThis.document = { activeElement: { tagName: 'INPUT' } } as unknown as Document
        空白を送る(null)
        assert.strictEqual(再生切り替え回数, 1, '入力欄フォーカス中の空白では切り替わらないこと')

        解除()
        assert.strictEqual(登録.処理, null, 'リスナーが解除されること')

        globalThis.window = originalWindow
        globalThis.document = originalDocument
    })
})

