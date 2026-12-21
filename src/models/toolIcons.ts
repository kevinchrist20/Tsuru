import { ToolRoute } from './Tool'

/**
 * Inline SVG path data per tool, rendered as stroke icons on 24x24 grids.
 */
export const toolIcons: Record<ToolRoute, string[]> = {
  [ToolRoute.Base64]: [
    'M4 7V5a1 1 0 0 1 1-1h2',
    'M20 7V5a1 1 0 0 0-1-1h-2',
    'M4 17v2a1 1 0 0 0 1 1h2',
    'M20 17v2a1 1 0 0 1-1 1h-2',
    'M8 12h8',
  ],
  [ToolRoute.Base64Image]: [
    'M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
    'M8.5 10a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z',
    'm21 15-5-5L5 21',
  ],
  [ToolRoute.Url]: [
    'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20z',
    'M2 12h20',
    'M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z',
  ],
  [ToolRoute.Html]: [
    'm18 16 4-4-4-4',
    'm6 8-4 4 4 4',
    'm14.5 4-5 16',
  ],
  [ToolRoute.Hex]: [
    'M12 2l7 4.1v11.8L12 22l-7-4.1V6.1z',
    'M12 8v8',
  ],
  [ToolRoute.Binary]: [
    'M4 5h7v7H4z',
    'M13 12h7v7h-7z',
  ],
  [ToolRoute.Base32]: [
    'M4 4h7v7H4z',
    'M13 4h7v7h-7z',
    'M4 13h7v7H4z',
    'M13 13h7v7h-7z',
  ],
  [ToolRoute.Unicode]: [
    'M4 7V4h16v3',
    'M9 20h6',
    'M12 4v16',
  ],
  [ToolRoute.Punycode]: [
    'm16 3 4 4-4 4',
    'M20 7H4',
    'm8 21-4-4 4-4',
    'M4 17h16',
  ],
  [ToolRoute.QuotedPrintable]: [
    'M8 3H7a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5a2 2 0 0 0 2 2h1',
    'M16 21h1a2 2 0 0 0 2-2v-5c0-1.1.9-2 2-2a2 2 0 0 1-2-2V5a2 2 0 0 0-2-2h-1',
  ],
  [ToolRoute.JsonFormatter]: [
    'M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z',
    'M14 3v6h6',
    'M9 13h6',
    'M9 17h4',
  ],
  [ToolRoute.JsonDiff]: [
    'M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7z',
    'M15 2v5h5',
    'M9 12h6',
    'M12 9v6',
    'M9 18h6',
  ],
  [ToolRoute.ColorConverter]: [
    'M12 3a9 9 0 0 0 0 18c1.7 0 3-1.3 3-3 0-.8-.3-1.5-.8-2-.5-.5-.8-1.2-.8-2 0-1.7 1.3-3 3-3H18a3 3 0 0 0 3-3c0-2.8-4-5-9-5z',
    'M7.5 10.5h.01',
    'M10 7h.01',
    'M14 7h.01',
    'M6 14h.01',
  ],
  [ToolRoute.ImageColorPicker]: [
    'm2 22 1-1h3l9-9',
    'M3 21v-3l9-9',
    'm15 6 3.4-3.4a2.1 2.1 0 1 1 3 3L18 9l.4.4a2.1 2.1 0 1 1-3 3l-3.8-3.8a2.1 2.1 0 1 1 3-3l.4.4z',
  ],
  [ToolRoute.YamlConverter]: [
    'M4 6h16',
    'M4 12h10',
    'M4 18h7',
    'm17 14 3 3-3 3',
    'M20 17h-6',
  ],
  [ToolRoute.XmlConverter]: [
    'm8 8-4 4 4 4',
    'm16 8 4 4-4 4',
    'M14 4l-4 16',
  ],
  [ToolRoute.CsvConverter]: [
    'M4 4h16v16H4z',
    'M4 10h16',
    'M4 15h16',
    'M10 4v16',
  ],
  [ToolRoute.Slugs]: [
    'm9 15 6-6',
    'M11 5l2-2a4 4 0 0 1 5.66 5.66l-2 2',
    'M13 19l-2 2a4 4 0 0 1-5.66-5.66l2-2',
  ],
  [ToolRoute.UUID]: [
    'M4 9h16',
    'M4 15h16',
    'M10 3 8 21',
    'M16 3l-2 18',
  ],
  [ToolRoute.Jwt]: [
    'M12 2l8 4v6c0 5-3.5 9-8 10-4.5-1-8-5-8-10V6z',
    'm9 12 2 2 4-4',
  ],
  [ToolRoute.HashGenerator]: [
    'M4 9h16',
    'M4 15h16',
    'M10 3 8 21',
    'M16 3l-2 18',
  ],
  [ToolRoute.HmacGenerator]: [
    'M21 2l-2 2',
    'm15.5 7.5 3 3L22 7l-3-3',
    'M11.39 11.61a5.5 5.5 0 1 1-7.78 7.78 5.5 5.5 0 0 1 7.78-7.78z',
    'm11.39 11.61 4.11-4.11',
  ],
  [ToolRoute.PasswordGenerator]: [
    'M4 4h16v16H4z',
    'M8 8h.01',
    'M16 8h.01',
    'M12 12h.01',
    'M8 16h.01',
    'M16 16h.01',
  ],
}
