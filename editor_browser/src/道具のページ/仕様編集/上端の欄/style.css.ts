import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 結果の印 = { attribute: 'data-result', value: { 失敗: 'failed', 成功: 'done' } } as const

export const 上端の欄のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const ファイル入力のクラス = style({ display: 'none' })

export const 結果の文のクラス = style({ padding: '4px 8px', borderRadius: 見た目.寸法.角丸, fontSize: 見た目.文字.小さい, ':empty': { display: 'none' } })

globalStyle(`${結果の文のクラス}[${結果の印.attribute}="${結果の印.value.失敗}"]`, {
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})

globalStyle(`${結果の文のクラス}[${結果の印.attribute}="${結果の印.value.成功}"]`, { color: 見た目.色.弱い文字 })

export const 送れなかった理由欄のクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '8px 12px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})

globalStyle(`${送れなかった理由欄のクラス}[hidden]`, { display: 'none' })

export const 変更先の無くなった下書きの通知欄のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    padding: '8px 12px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    ':empty': { display: 'none' },
})

export const 変更先の無くなった下書きの行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 変更先の無くなった下書きの文のクラス = style({ flex: '1 1 12em', minWidth: 0, whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' })
