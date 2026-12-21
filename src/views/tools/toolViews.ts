import type { Component } from 'vue'
import { ToolRoute } from '../../models/Tool'
import Base32View from './Base32View.vue'
import Base64ImageView from './Base64ImageView.vue'
import Base64View from './Base64View.vue'
import BinaryView from './BinaryView.vue'
import ColorConverterView from './ColorConverterView.vue'
import CsvConverterView from './CsvConverterView.vue'
import HashView from './HashView.vue'
import HexView from './HexView.vue'
import HmacView from './HmacView.vue'
import HtmlView from './HtmlView.vue'
import ImageColorPickerView from './ImageColorPickerView.vue'
import JsonDiffView from './JsonDiffView.vue'
import JsonView from './JsonView.vue'
import JwtView from './JwtView.vue'
import PasswordView from './PasswordView.vue'
import PunycodeView from './PunycodeView.vue'
import QuotedPrintableView from './QuotedPrintableView.vue'
import SlugView from './SlugView.vue'
import UnicodeView from './UnicodeView.vue'
import UrlView from './UrlView.vue'
import UuidView from './UuidView.vue'
import XmlConverterView from './XmlConverterView.vue'
import YamlConverterView from './YamlConverterView.vue'

/**
 * Registry of implemented tool views.
 *
 * Add new tools here as they are built. Any route without an entry falls back to
 * `ComingSoonView` so unfinished tools never render the wrong screen.
 */
export const toolViews: Partial<Record<ToolRoute, Component>> = {
  [ToolRoute.Base64]: Base64View,
  [ToolRoute.Base64Image]: Base64ImageView,
  [ToolRoute.Url]: UrlView,
  [ToolRoute.Html]: HtmlView,
  [ToolRoute.Hex]: HexView,
  [ToolRoute.Binary]: BinaryView,
  [ToolRoute.Base32]: Base32View,
  [ToolRoute.Unicode]: UnicodeView,
  [ToolRoute.Punycode]: PunycodeView,
  [ToolRoute.QuotedPrintable]: QuotedPrintableView,
  [ToolRoute.JsonFormatter]: JsonView,
  [ToolRoute.JsonDiff]: JsonDiffView,
  [ToolRoute.ColorConverter]: ColorConverterView,
  [ToolRoute.ImageColorPicker]: ImageColorPickerView,
  [ToolRoute.YamlConverter]: YamlConverterView,
  [ToolRoute.XmlConverter]: XmlConverterView,
  [ToolRoute.CsvConverter]: CsvConverterView,
  [ToolRoute.Slugs]: SlugView,
  [ToolRoute.UUID]: UuidView,
  [ToolRoute.Jwt]: JwtView,
  [ToolRoute.HashGenerator]: HashView,
  [ToolRoute.HmacGenerator]: HmacView,
  [ToolRoute.PasswordGenerator]: PasswordView,
}
