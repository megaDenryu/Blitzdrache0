import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 上端の欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 名前とIDの行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px 16px', minWidth: 0 })

export const 名前の表示のクラス = style({ fontWeight: 'bold', fontSize: '18px', overflowWrap: 'anywhere' })

export const キャラのIDの欄のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px', minWidth: 0 })

export const 欄の名前のクラス = style({ color: 見た目.色.弱い文字, fontSize: 見た目.文字.小さい })

export const IDの全部の欄のクラス = style({ width: '24rem', maxWidth: '100%', fontFamily: 'monospace' })

export const 配置の印のクラス = style({
    padding: '4px 8px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    fontSize: 見た目.文字.小さい,
    lineHeight: 1.6,
    overflowWrap: 'anywhere',
})

globalStyle(`${配置の印のクラス}[hidden]`, { display: 'none' })

export const 重複の印のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'flex-start',
    gap: '6px',
    padding: '8px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
    fontSize: 見た目.文字.小さい,
    lineHeight: 1.6,
    overflowWrap: 'anywhere',
})

globalStyle(`${重複の印のクラス}[hidden]`, { display: 'none' })

export const 重複の見出しのクラス = style({ fontWeight: 'bold' })

export const ファイルの列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '2px', minWidth: 0, fontFamily: 'monospace' })
