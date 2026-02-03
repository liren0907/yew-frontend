# Chat Markdown Rendering Development Plan

## Goals
- Render Markdown content from Ollama responses as safe HTML inside chat bubbles
- Keep existing API calls and state management intact, changing only the presentation layer

## Current State
- Chat page location: src/components/pages/chat.rs
- Messages are displayed as plain text via `msg.content`
- No Markdown parsing or HTML sanitization in place

## Technical Approach
### Markdown Parsing
- Use a Rust Markdown parser (e.g., pulldown-cmark or comrak)
- Convert `msg.content` into an HTML string

### HTML Sanitization
- Use ammonia with a whitelist-based sanitizer
- Allow basic tags: p, strong, em, code, pre, ul, ol, li, a, blockquote, h1-h6
- Disallow all scripts, on* events, and non-whitelisted tags/attributes
- If a tags are allowed, enforce rel="noopener"

### Yew Rendering
Option A: Insert sanitized HTML directly into the message bubble  
Option B: Use a NodeRef to set innerHTML on a div  
Recommend Option A to preserve the existing component structure and styling

## Scope of Changes
- Message rendering section in chat.rs
- Add Markdown parsing and sanitization helpers (in chat.rs or a utility module)
- Add dependencies in Cargo.toml (Markdown parser + ammonia)

## UI and Styling
- Keep existing bubble styles
- Add Tailwind/DaisyUI styling for Markdown elements
  - code/pre: background, padding, rounded corners
  - blockquote: left border and subtle background
  - li: proper indentation

## Streaming Considerations (If Enabled Later)
- Simple approach: re-parse and re-sanitize on every incremental update
- Advanced approach: render only after complete paragraphs or code fences to reduce reflows

## Validation Plan
- General Markdown:
  - bold, italic, lists, headings, links
- Code blocks:
  - fenced code blocks, inline code
- Security:
  - scripts, onerror, iframes should be removed
- UX:
  - long content and multi-paragraph rendering should not break layout

## Deliverables
- Chat responses render Markdown correctly
- No XSS risk from injected content
- Visual style remains consistent with the current UI
