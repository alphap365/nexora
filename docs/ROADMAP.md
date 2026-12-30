# Nexora — Suggested Features and Product Roadmap

## Product vision

Nexora should be an open, intelligent news discovery and reading
platform. It should help people discover, search, organize,
understand, and follow news from sources around the world.

Core principles:

- Open and source-transparent
- Fast and lightweight
- Privacy-respecting
- Personalized but user-controlled
- AI-optional
- Powered by RSNews

## 1. Essential features

### A. News discovery

- Top stories and latest news
- Category-based browsing
- Topic and keyword search
- Country and region filtering
- Language filtering
- Multiple publisher support
- RSS and Atom feed support
- Trending topics
- Breaking-news section

### B. Reading experience

- Clean, distraction-free article reader
- Original publisher link
- Full article extraction where permitted
- Reading progress
- Bookmarks and saved articles
- Reading history
- Dark, light, and system themes
- Adjustable font size
- Article sharing
- Offline reading

### C. Content organization

- Personalized home feed
- Custom topics and interests
- Follow and unfollow publishers
- Custom news collections
- Duplicate article detection
- Related article recommendations
- Story grouping across publishers
- Search filters and sorting

### D. Trust and transparency

- Publisher attribution
- Original publication date
- Last updated date
- Canonical article URL
- Source transparency
- Clear distinction between reporting, opinion, and analysis
- Corrections and update indicators

## 2. Distinctive features

### A. Story intelligence

- Group multiple articles covering the same event
- Story timelines
- Publisher comparison
- Developing-story updates
- Related coverage

### B. Topic explorer

- Topic relationships
- Historical coverage
- Key people and organizations
- Related events

### C. Multiple perspectives

- Side-by-side coverage
- Compare reported facts
- Agreement and disagreement indicators
- Links to original reporting

### D. Advanced news search

- Exact phrase search
- Publisher and domain filters
- Date ranges
- Topic filters
- Boolean search
- Relevance and chronological sorting

### E. News briefings

- Morning and evening briefings
- Important developing stories
- Topic-specific digests
- Weekly news summaries

## 3. Platform and usability

- Responsive desktop and mobile interface
- Progressive Web App (PWA) support
- Keyboard shortcuts
- Accessibility (WCAG)
- Multi-language interface
- Local preferences storage
- Import and export settings
- OPML feed import and export
- Data backup and restore
- Configurable notifications
- Privacy controls
- Fast loading and caching
- Reading mode that removes unnecessary page elements where permitted
- Smart notifications for followed topics
- Reading statistics
- Optional cross-device synchronization
- Personal data export in JSON

## 4. RSNews integration

Recommended responsibility split:

**Nexora** — application and user experience

- News discovery interface
- Search and browsing experience
- Topics and bookmarks
- Reading history
- Article reader and presentation
- Personalization and user preferences
- Story views and briefings

**RSNews** — Rust-based news engine

- News acquisition
- RSS and Atom processing
- Article extraction
- Deduplication
- Search and ranking
- Story clustering
- Content normalization
- Asynchronous processing

Architecture recommendations:

- Keep RSNews independent of Nexora.
- Define a stable, versioned interface between them.
- Use asynchronous operations for network-heavy work.
- Cache results to avoid unnecessary repeated fetching.
- Keep user preferences and application data outside the news engine.
- Allow RSNews to be replaced or upgraded without rewriting Nexora.
- Do not make AI APIs mandatory for basic news functionality.

## 5. Development priorities

- **P0 — Foundation:** news discovery, search, categories, RSS and Atom
  support, article reader, bookmarks, reading history, themes
- **P1 — Complete product:** personalization, publisher following,
  story grouping, offline reading, notifications
- **P2 — Differentiation:** story intelligence, multiple perspectives,
  topic explorer, advanced search
- **P3 — Intelligence:** news briefings, optional AI summaries,
  semantic search, intelligent recommendations
- **P4 — Ecosystem:** cross-device synchronization, PWA, integrations,
  import and export, developer API

## 6. Features to avoid initially

- Mandatory account registration
- Mandatory cloud synchronization
- AI-generated summaries for every article
- Social networking features
- Excessive gamification
- Too many recommendation algorithms
- Complicated microservices architecture

## 7. Proposed product identity

Nexora is an open, intelligent news discovery and reading platform.
It should be:

- Open and source-transparent
- Fast and lightweight
- Privacy-respecting
- Personalized but user-controlled
- AI-optional
- Powered by RSNews

### Signature product difference

> Make story-centric news discovery Nexora's defining feature.

Most conventional news readers organize content around individual
articles. Nexora should organize content around events and stories,
allowing readers to follow how a story develops across multiple
publishers.

This should be the defining product difference, rather than simply
adding more features.

---

*Note: this document contains product recommendations, not a verified
audit of the current Nexora repository. The feature list should be
compared with the existing implementation before being turned into
development tasks.*
