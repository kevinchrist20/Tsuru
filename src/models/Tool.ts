export enum ToolRoute {
  Base64 = 'base64',
  Base64Image = 'base64Image',
  Url = 'url',
  Html = 'html',
  Hex = 'hex',
  Binary = 'binary',
  Base32 = 'base32',
  Unicode = 'unicode',
  Punycode = 'punycode',
  QuotedPrintable = 'quotedPrintable',
  JsonFormatter = 'jsonFormatter',
  JsonDiff = 'jsonDiff',
  HashGenerator = 'hashGenerator',
  HmacGenerator = 'hmacGenerator',
  PasswordGenerator = 'passwordGenerator',
  ColorConverter = 'colorConverter',
  ImageColorPicker = 'imageColorPicker',
  YamlConverter = 'yamlConverter',
  XmlConverter = 'xmlConverter',
  CsvConverter = 'csvConverter',
  Slugs = 'slug',
  UUID = 'uuid',
  Jwt = 'jwt',
}

export enum ToolCategory {
  EncodeDecode = 'Encoders & Decoders',
  Generators = 'Generators',
  Data = 'Data & Converters',
  Cryptography = 'Cryptography & Security',
  Everyday = 'Everyday Helpers',
}

export interface Tool {
  name: string
  sub: string
  description: string
  route: ToolRoute
  category: ToolCategory
  icon?: string
}

export function getTools(): Tool[] {
  return [
    {
      name: 'Base64 Encoder/Decoder',
      sub: 'Base64 Encoder/Decoder is a utility for converting text to Base64 or decoding Base64 to text. It comprises two modes: Base64 Encoder and Base64 Decoder.',
      description: `
        <p><a href="https://en.wikipedia.org/wiki/Base64"><b>Base64</b></a> is a binary-to-text encoding representing binary data in an ASCII string format. Base64 encoding uses different 64 ASCII characters including uppercase letters A-Z, lowercase letters a-z, 
        digits 0-9, and the special symbols + and / to represent binary data in a text format.</p><br/>
                
        <p><b>Base64 Encoder</b> - Converts plain text or binary data into a Base64 encoded format, increasing readability and ensuring compatibility with systems that only support ASCII characters.</p>
        <p>Enter text in the input field, and the output Base64 will be displayed accordingly.</p><br/>
 
        <p><b>Base64 Decoder</b> - Reverses the process, converting Base64 encoded data back into its original form, facilitating data transfer and interpretation across different platforms.</p>
        <p>Paste Base64 in the input field, and the output string will be displayed accordingly.</p><br/>

        <p><b>Options</b> - Enable the URL-safe alphabet for URL- and filename-friendly output, or disable padding to omit trailing <code>=</code> characters.</p>
      `,
      route: ToolRoute.Base64,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Base64 Image Encoder/Decoder',
      sub: 'Base64 Image encoding is a versatile tool for converting images to Base64 strings or decoding Base64-encoded images. A Base64 encoded image is the result of converting a binary image to a Base64 string.',
      description: `
        <p><a href="https://en.wikipedia.org/wiki/Base64"><b>Base64 Image</b></a> encoding simplifies the process of encoding images into Base64 strings and decoding Base64-encoded images. 
        Base64 encoding represents binary data in ASCII format, allowing images to be embedded directly into HTML, CSS, or XML files.</p><br/>
                
        <p><b>Base64 Image Encoder</b> - Converts an image to Base64 by browsing an image file locally.
        When the process is done, the input image and Base64 output will be displayed accordingly.</p>
        <p>Maximum file size supported is 8 MB.</p><br/>
                
        <p><b>Base64 Image Decoder</b> - Converts a Base64 string to an image by pasting a Base64 string in the input field. The output image will show up instantly.</p>
        <p>For a large image, this process may take a moment.</p>
      `,
      route: ToolRoute.Base64Image,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'URL Encoder/Decoder',
      sub: 'Percent-encode or decode URLs and URI components, with component and full-URL modes.',
      description: `
        <p><a href="https://en.wikipedia.org/wiki/Percent-encoding"><b>Percent-encoding</b></a> (URL encoding) encodes reserved and unsafe characters in a URI so they can be transmitted safely.</p><br/>

        <p><b>URL Encoder</b> - Encodes text so it can appear inside a URL. <b>Component</b> mode matches <code>encodeURIComponent</code> and is right for query values; <b>Full URL</b> mode matches <code>encodeURI</code> and keeps reserved characters like <code>/</code>, <code>?</code> and <code>&amp;</code>.</p><br/>

        <p><b>URL Decoder</b> - Converts percent-encoded text back to its original form.</p>
      `,
      route: ToolRoute.Url,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'HTML Entity Encoder/Decoder',
      sub: 'Escape text for HTML and decode entities like <, & and numeric character references.',
      description: `
        <p><b>HTML entities</b> are escape sequences used to safely display characters such as <code>&lt;</code>, <code>&gt;</code> and <code>&amp;</code> in markup.</p><br/>

        <p><b>HTML Entity Encoder</b> - Escapes <code>&amp;</code>, <code>&lt;</code>, <code>&gt;</code>, <code>&quot;</code> and <code>&#39;</code> so text can be embedded in HTML without changing its meaning.</p><br/>

        <p><b>HTML Entity Decoder</b> - Converts named and numeric character references back to text. Unknown entities are left untouched.</p>
      `,
      route: ToolRoute.Html,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Hex Encoder/Decoder',
      sub: 'Convert text to hexadecimal bytes and back, with optional uppercase output.',
      description: `
        <p><b>Hexadecimal</b> is a base-16 representation of binary data, commonly used to inspect bytes.</p><br/>

        <p><b>Hex Encoder</b> - Encodes text as UTF-8 bytes in hexadecimal. Toggle uppercase to switch between <code>0a</code> and <code>0A</code>.</p><br/>

        <p><b>Hex Decoder</b> - Accepts upper or lowercase digits, optional <code>0x</code> prefix and whitespace between byte pairs.</p>
      `,
      route: ToolRoute.Hex,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Binary Encoder/Decoder',
      sub: 'Convert text to 8-bit binary groups and decode binary back to text.',
      description: `
        <p><b>Binary</b> encoding shows the UTF-8 bytes behind a string as <code>0</code>s and <code>1</code>s.</p><br/>

        <p><b>Binary Encoder</b> - Produces space-separated 8-bit groups for each byte of the input.</p><br/>

        <p><b>Binary Decoder</b> - Accepts spaced groups of exactly 8 bits or a compact bit string whose length is a multiple of 8.</p>
      `,
      route: ToolRoute.Binary,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Base32 Encoder/Decoder',
      sub: 'RFC 4648 Base32 with optional padding.',
      description: `
        <p><a href="https://en.wikipedia.org/wiki/Base32"><b>Base32</b></a> encodes binary data with an alphabet of 32 letters and digits, useful in case-insensitive or URL-safe contexts.</p><br/>

        <p><b>Base32 Encoder</b> - Encodes text with the RFC 4648 alphabet. Toggle padding to omit trailing <code>=</code> characters.</p><br/>

        <p><b>Base32 Decoder</b> - Accepts uppercase or lowercase input, with or without padding and whitespace.</p>
      `,
      route: ToolRoute.Base32,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Unicode Escape/Unescape',
      sub: String.raw`Encode text as \uXXXX escapes and decode them back, including surrogate pairs.`,
      description: String.raw`
        <p><b>Unicode escapes</b> represent characters with <code>\uXXXX</code> code point escapes, useful for embedding text in JSON, source code or configs.</p><br/>

        <p><b>Unicode Encoder</b> - Keeps printable ASCII as-is (except backslashes) and escapes every other character, using surrogate pairs for characters beyond the BMP. Newlines become <code>\u000a</code>.</p><br/>

        <p><b>Unicode Decoder</b> - Understands <code>\uXXXX</code>, <code>\xXX</code> and short escapes like <code>\n</code>, <code>\t</code> and <code>\\</code>, and rejects lone surrogates.</p>
      `,
      route: ToolRoute.Unicode,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Punycode / IDN Converter',
      sub: 'Convert Unicode domains to punycode (xn--…) and back, label by label.',
      description: `
        <p><a href="https://en.wikipedia.org/wiki/Punycode"><b>Punycode</b></a> is the encoding behind internationalized domain names: non-ASCII labels become <code>xn--</code> labels that legacy DNS can carry.</p><br/>

        <p><b>Punycode Encoder</b> - Lowercases the input and converts each non-ASCII label to its <code>xn--</code> form. ASCII labels pass through unchanged.</p><br/>

        <p><b>Punycode Decoder</b> - Converts <code>xn--</code> labels back to Unicode. Note this is per-label punycode conversion, not full IDNA validation.</p>
      `,
      route: ToolRoute.Punycode,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'Quoted-Printable Encoder/Decoder',
      sub: 'RFC 2045 quoted-printable with 76-character soft breaks.',
      description: `
        <p><b>Quoted-printable</b> is a MIME content-transfer-encoding that keeps mostly-ASCII text readable while escaping bytes that would break mail transport.</p><br/>

        <p><b>Quoted-Printable Encoder</b> - Keeps printable ASCII literal, escapes <code>=</code> as <code>=3D</code>, encodes every other byte as <code>=XX</code>, encodes trailing whitespace, and wraps lines at 76 characters with <code>=</code> soft breaks.</p><br/>

        <p><b>Quoted-Printable Decoder</b> - Removes soft breaks, drops trailing whitespace per the RFC, and expands <code>=XX</code> sequences.</p>
      `,
      route: ToolRoute.QuotedPrintable,
      category: ToolCategory.EncodeDecode,
    },
    {
      name: 'JSON Formatter / Validator / Minifier',
      sub: 'Beautify, validate and minify JSON with precise error locations.',
      description: `
        <p><b>JSON</b> is a lightweight data-interchange format. This tool formats, validates and minifies JSON entirely on your machine.</p><br/>

        <p><b>Format</b> - Parses the input and pretty-prints it with 2- or 4-space indentation. Object key order and large numeric values are preserved exactly.</p><br/>

        <p><b>Minify</b> - Removes insignificant whitespace so the document fits on a single line, ready for embedding or transport.</p><br/>

        <p><b>Validation</b> - Invalid input is reported with the line and column of the first syntax error. Nothing is uploaded or sent anywhere.</p>
      `,
      route: ToolRoute.JsonFormatter,
      category: ToolCategory.Data,
    },
    {
      name: 'JSON Diff / Compare',
      sub: 'Compare two JSON documents structurally with path-aware changes and optional array-order matching.',
      description: `
        <p><b>JSON Diff</b> compares two JSON documents structurally instead of line by line, so formatting and object key order never show up as changes.</p><br/>

        <p><b>Path-aware results</b> - Every added, removed and changed value is listed with a path such as <code>$.user.name</code> or <code>$.items[0]</code>, together with its before and after values.</p><br/>

        <p><b>Ignore array order</b> - Enable this option to match array items as an unordered collection, so reordering alone is not reported. Duplicate values are matched one at a time.</p><br/>

        <p><b>Local and private</b> - Both documents are compared on your machine; nothing is uploaded.</p>
      `,
      route: ToolRoute.JsonDiff,
      category: ToolCategory.Data,
    },
    {
      name: 'YAML ↔ JSON Converter',
      sub: 'Convert YAML to JSON and back, with anchors, aliases and comments resolved.',
      description: `
        <p><b>YAML ↔ JSON</b> converts between the two data formats.</p><br/>

        <p><b>YAML → JSON</b> parses YAML, resolves anchors and aliases, and drops comments before printing formatted JSON. <b>JSON → YAML</b> emits a fresh YAML document with the same data.</p><br/>

        <p><b>Local and private</b> - conversions run on your machine; nothing is uploaded.</p>
      `,
      route: ToolRoute.YamlConverter,
      category: ToolCategory.Data,
    },
    {
      name: 'JSON ↔ XML Converter',
      sub: 'Convert JSON to XML and back with attributes, text and repeated elements mapped predictably.',
      description: `
        <p><b>JSON ↔ XML</b> converts between JSON and XML using a predictable mapping.</p><br/>

        <p>Object keys become elements, arrays repeat the element name, attributes use the <code>@name</code> prefix and text content uses <code>#text</code>. The root element name is configurable for JSON → XML output.</p><br/>

        <p>XML has no native types or arrays: text values come back as strings and repeated elements become JSON arrays.</p>
      `,
      route: ToolRoute.XmlConverter,
      category: ToolCategory.Data,
    },
    {
      name: 'CSV ↔ JSON Converter',
      sub: 'Convert CSV rows to JSON objects and JSON arrays back to CSV.',
      description: `
        <p><b>CSV ↔ JSON</b> converts tabular data in both directions.</p><br/>

        <p><b>CSV → JSON</b> uses the first row as headers and produces an array of objects. <b>JSON → CSV</b> accepts an array of objects (or primitive values); nested objects and arrays are written as compact JSON strings. Comma, semicolon and tab delimiters are supported.</p><br/>

        <p><b>Local and private</b> - conversions run on your machine; nothing is uploaded.</p>
      `,
      route: ToolRoute.CsvConverter,
      category: ToolCategory.Data,
    },
    {
      name: 'Slugs',
      sub: 'Slugs Generator',
      description: 'It slugify words to an SEO-friendly and human-readable URL slug for SEO optimization. A URL slug is the part located at the very end of a URL that refers to a page or post on a website.',
      route: ToolRoute.Slugs,
      category: ToolCategory.Generators,
    },
    {
      name: 'UUID',
      sub: 'UUID Generator',
      description: 'UUID is an abbreviation standing for Universally Unique Identifier. A UUID is a 128-bit value used to identify a computer resource to ensure its uniqueness.',
      route: ToolRoute.UUID,
      category: ToolCategory.Generators,
    },
    {
      name: 'JWT Decoder',
      sub: 'Decode JSON Web Tokens to inspect the header and payload. Decoding only — signatures are not verified.',
      description: `
        <p>A <b>JSON Web Token</b> is a compact, URL-safe token made of a Base64URL-encoded header, payload and signature joined by dots.</p><br/>

        <p><b>JWT Decoder</b> - Splits the token, decodes the header and payload, and pretty-prints the JSON for inspection.</p><br/>

        <p><b>Security note</b> - This tool only <i>decodes</i>. It never verifies the signature, so a decoded payload is not proof that the token is valid.</p>
      `,
      route: ToolRoute.Jwt,
      category: ToolCategory.Cryptography,
    },
    {
      name: 'Hash Generator',
      sub: 'Compute MD5, SHA-1, SHA-256 and SHA-512 hashes for text or local files.',
      description: `
        <p><b>Hash Generator</b> computes a cryptographic digest of text or a local file.</p><br/>

        <p>Choose MD5, SHA-1, SHA-256 or SHA-512 and copy the result as lowercase hex or Base64. Files are streamed through the hasher locally and are never uploaded.</p><br/>

        <p><b>Security note</b> - MD5 and SHA-1 are provided for compatibility and checksums; prefer SHA-256 or SHA-512 for new work.</p>
      `,
      route: ToolRoute.HashGenerator,
      category: ToolCategory.Cryptography,
    },
    {
      name: 'HMAC Generator',
      sub: 'Compute keyed HMAC digests for text or local files.',
      description: `
        <p><b>HMAC Generator</b> computes a keyed hash for text or a local file.</p><br/>

        <p>Choose MD5, SHA-1, SHA-256 or SHA-512, enter a secret key, and copy the result as lowercase hex or Base64. The key and file contents stay on your machine.</p><br/>

        <p><b>Security note</b> - use SHA-256 or SHA-512 for new applications; the MD5 and SHA-1 variants exist for protocol compatibility.</p>
      `,
      route: ToolRoute.HmacGenerator,
      category: ToolCategory.Cryptography,
    },
    {
      name: 'Password Generator',
      sub: 'Generate strong passwords with configurable length, character sets and a strength meter.',
      description: `
        <p><b>Password Generator</b> creates a random password using the operating system's random source.</p><br/>

        <p>Choose a length and any combination of lowercase, uppercase, digits and symbols. The generator guarantees at least one character from every selected set, can exclude ambiguous characters like <code>O</code>, <code>0</code>, <code>I</code> and <code>l</code>, and shows an estimated entropy score.</p><br/>

        <p>Passwords are generated locally and are never stored or transmitted.</p>
      `,
      route: ToolRoute.PasswordGenerator,
      category: ToolCategory.Cryptography,
    },
    {
      name: 'Color Converter',
      sub: 'Convert HEX, RGB and HSL colors live, with a native color picker.',
      description: `
        <p><b>Color Converter</b> translates a color between HEX, RGB and HSL representations.</p><br/>

        <p>Type or paste any supported format, or use the native color picker. Every representation updates as you type, and each code can be copied with one click. Alpha is supported through 4/8-digit HEX, <code>rgba()</code> and <code>hsla()</code>.</p><br/>

        <p><b>Local and private</b> - colors are converted on your machine; nothing is uploaded.</p>
      `,
      route: ToolRoute.ColorConverter,
      category: ToolCategory.Everyday,
    },
    {
      name: 'Image Color Picker',
      sub: 'Sample colors from a local image, extract its dominant palette, or pick a color directly.',
      description: `
        <p><b>Image Color Picker</b> loads a local image and lets you sample the exact color of any pixel.</p><br/>

        <p>Drop a PNG, JPEG, WebP or GIF up to 8 MB. Click anywhere on the image to read its HEX, RGB and HSL values, or choose one of the dominant colors extracted from the image. Every code can be copied with one click.</p><br/>

        <p><b>No image handy?</b> Use the built-in color picker to choose a color directly. Both the image and the picker stay entirely on your machine.</p>
      `,
      route: ToolRoute.ImageColorPicker,
      category: ToolCategory.Everyday,
    },
  ]
}

export function getToolByRoute(route: ToolRoute | string): Tool | undefined {
  return getTools().find(tool => tool.route === route)
}
