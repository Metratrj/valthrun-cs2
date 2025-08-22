// Valthrun-CS2 Documentation Search System
// Client-side search with fuzzy matching and ranking

class DocumentationSearch {
    constructor() {
        this.searchIndex = [];
        this.searchResults = [];
        this.currentQuery = '';
        this.isInitialized = false;
        
        this.initializeSearch();
    }

    async initializeSearch() {
        try {
            // Build search index from documentation content
            await this.buildSearchIndex();
            this.isInitialized = true;
            console.log('✅ Search system initialized with', this.searchIndex.length, 'items');
        } catch (error) {
            console.error('❌ Failed to initialize search:', error);
        }
    }

    async buildSearchIndex() {
        // API Documentation entries
        const apiEntries = [
            {
                id: 'cs2-core',
                title: 'CS2 Core Module',
                description: 'Core CS2 game interface with memory access, entity management, and state handling',
                url: './api/cs2/index.html',
                category: 'API',
                keywords: ['cs2', 'core', 'memory', 'entity', 'state', 'handle', 'game'],
                content: 'CS2Handle EntityList StateCS2Memory schema offsets memory reading entity system'
            },
            {
                id: 'controller-module',
                title: 'Controller Module',
                description: 'Enhancement system with ESP, trigger bot, and visual overlay capabilities',
                url: './api/controller/index.html',
                category: 'API',
                keywords: ['controller', 'esp', 'trigger', 'bot', 'enhancement', 'wallhack'],
                content: 'ESP trigger bot wallhack enhancement visual overlay settings UI ImGui'
            },
            {
                id: 'overlay-module',
                title: 'Overlay Module',
                description: 'High-performance rendering system for game overlays with DirectX integration',
                url: './api/overlay/index.html',
                category: 'API',
                keywords: ['overlay', 'rendering', 'directx', 'graphics', 'draw', 'font'],
                content: 'DirectX rendering overlay graphics drawing primitives fonts geometry performance'
            },
            {
                id: 'radar-system',
                title: 'Radar System',
                description: 'Network-based radar sharing with client-server architecture',
                url: './api/radar/index.html',
                category: 'API',
                keywords: ['radar', 'network', 'websocket', 'client', 'server', 'sharing'],
                content: 'radar WebSocket network client server data sharing game information broadcasting'
            },
            {
                id: 'utils-state',
                title: 'Utils State Module',
                description: 'State management utilities for shared application state',
                url: './api/utils/index.html',
                category: 'API',
                keywords: ['utils', 'state', 'registry', 'management', 'dependency'],
                content: 'StateRegistry state management dependency injection lifecycle utilities'
            },
            {
                id: 'cs2-schema',
                title: 'CS2 Schema System',
                description: 'CS2 game schema definitions and code generation tools',
                url: './api/utils/index.html#cs2-schema',
                category: 'API',
                keywords: ['schema', 'cs2', 'generation', 'types', 'offsets'],
                content: 'schema provider generated types class definitions field metadata offsets'
            }
        ];

        // Guide entries
        const guideEntries = [
            {
                id: 'getting-started',
                title: 'Getting Started Guide',
                description: 'Complete setup and installation guide for Valthrun-CS2',
                url: './guides/getting-started.html',
                category: 'Guides',
                keywords: ['getting', 'started', 'setup', 'installation', 'requirements', 'build'],
                content: 'installation setup build requirements Rust cargo compilation dependencies'
            },
            {
                id: 'cs2-internals',
                title: 'CS2 Internals Deep Dive',
                description: 'Comprehensive guide to CS2 internal architecture and memory structures',
                url: './guides/cs2-internals/index.html',
                category: 'Guides',
                keywords: ['cs2', 'internals', 'memory', 'architecture', 'entity', 'system'],
                content: 'CS2 internals memory layout entity system schema architecture game engine'
            },
            {
                id: 'architecture-guide',
                title: 'System Architecture',
                description: 'Overview of Valthrun-CS2 framework architecture and design patterns',
                url: './guides/architecture/index.html',
                category: 'Guides',
                keywords: ['architecture', 'design', 'patterns', 'framework', 'modules'],
                content: 'system architecture design patterns module dependencies data flow performance'
            }
        ];

        // Example entries
        const exampleEntries = [
            {
                id: 'basic-examples',
                title: 'Basic Code Examples',
                description: 'Practical examples demonstrating Valthrun-CS2 framework usage',
                url: './examples/basic-examples.html',
                category: 'Examples',
                keywords: ['examples', 'code', 'tutorial', 'demo', 'usage'],
                content: 'code examples tutorials demos entity iteration memory reading ESP rendering'
            }
        ];

        // Combine all entries
        this.searchIndex = [
            ...apiEntries,
            ...guideEntries,
            ...exampleEntries
        ];

        // Add full-text content for better search
        this.searchIndex.forEach(item => {
            item.searchText = [
                item.title,
                item.description,
                item.keywords.join(' '),
                item.content
            ].join(' ').toLowerCase();
        });
    }

    search(query) {
        if (!this.isInitialized || !query || query.length < 2) {
            return [];
        }

        this.currentQuery = query.toLowerCase();
        const results = [];

        this.searchIndex.forEach(item => {
            const score = this.calculateRelevanceScore(item, this.currentQuery);
            if (score > 0) {
                results.push({
                    ...item,
                    score: score,
                    matches: this.findMatches(item, this.currentQuery)
                });
            }
        });

        // Sort by relevance score (highest first)
        results.sort((a, b) => b.score - a.score);

        this.searchResults = results;
        return results;
    }

    calculateRelevanceScore(item, query) {
        let score = 0;
        const queryWords = query.split(/\s+/).filter(word => word.length > 1);
        
        queryWords.forEach(word => {
            // Title matches (highest weight)
            if (item.title.toLowerCase().includes(word)) {
                score += 100;
                if (item.title.toLowerCase().startsWith(word)) {
                    score += 50; // Bonus for starting with query
                }
            }

            // Keyword matches (high weight)
            item.keywords.forEach(keyword => {
                if (keyword.includes(word)) {
                    score += 75;
                    if (keyword === word) {
                        score += 25; // Exact keyword match bonus
                    }
                }
            });

            // Description matches (medium weight)
            if (item.description.toLowerCase().includes(word)) {
                score += 50;
            }

            // Content matches (lower weight)
            if (item.content.toLowerCase().includes(word)) {
                score += 25;
            }

            // Category matches
            if (item.category.toLowerCase().includes(word)) {
                score += 30;
            }
        });

        // Fuzzy matching bonus
        if (this.fuzzyMatch(item.searchText, query)) {
            score += 10;
        }

        return score;
    }

    fuzzyMatch(text, query) {
        // Simple fuzzy matching implementation
        const threshold = 0.6;
        let matches = 0;
        const queryChars = query.replace(/\s/g, '');
        
        for (let char of queryChars) {
            if (text.includes(char)) {
                matches++;
            }
        }
        
        return (matches / queryChars.length) >= threshold;
    }

    findMatches(item, query) {
        const matches = [];
        const queryWords = query.split(/\s+/).filter(word => word.length > 1);
        
        queryWords.forEach(word => {
            if (item.title.toLowerCase().includes(word)) {
                matches.push({ type: 'title', text: word });
            }
            if (item.keywords.some(k => k.includes(word))) {
                matches.push({ type: 'keyword', text: word });
            }
            if (item.description.toLowerCase().includes(word)) {
                matches.push({ type: 'description', text: word });
            }
        });
        
        return matches;
    }

    highlightMatches(text, query) {
        if (!query) return text;
        
        const queryWords = query.split(/\s+/).filter(word => word.length > 1);
        let highlightedText = text;
        
        queryWords.forEach(word => {
            const regex = new RegExp(`(${word})`, 'gi');
            highlightedText = highlightedText.replace(regex, '<mark>$1</mark>');
        });
        
        return highlightedText;
    }

    getSearchSuggestions(query) {
        const suggestions = new Set();
        
        this.searchIndex.forEach(item => {
            item.keywords.forEach(keyword => {
                if (keyword.toLowerCase().includes(query.toLowerCase()) && keyword !== query) {
                    suggestions.add(keyword);
                }
            });
            
            if (item.title.toLowerCase().includes(query.toLowerCase())) {
                suggestions.add(item.title);
            }
        });
        
        return Array.from(suggestions).slice(0, 5);
    }

    getPopularSearches() {
        return [
            'CS2 core',
            'ESP system',
            'entity list',
            'memory reading',
            'trigger bot',
            'overlay rendering',
            'radar client',
            'getting started',
            'architecture',
            'examples'
        ];
    }

    getCategoryResults(category) {
        return this.searchIndex.filter(item => 
            item.category.toLowerCase() === category.toLowerCase()
        );
    }
}

// Global search instance
window.documentationSearch = new DocumentationSearch();

// Search UI Management
class SearchUI {
    constructor() {
        this.searchModal = null;
        this.searchInput = null;
        this.searchResults = null;
        this.isVisible = false;
        
        this.initializeUI();
        this.bindEvents();
    }

    initializeUI() {
        // Create search modal HTML
        const modalHTML = `
            <div id="search-modal" class="search-modal" style="display: none;">
                <div class="search-modal-backdrop" onclick="searchUI.hideSearch()"></div>
                <div class="search-modal-content">
                    <div class="search-input-container">
                        <input type="text" id="search-input" placeholder="Search documentation..." autocomplete="off">
                        <button class="search-close" onclick="searchUI.hideSearch()">×</button>
                    </div>
                    <div id="search-results" class="search-results"></div>
                    <div class="search-footer">
                        <div class="search-shortcuts">
                            <span><kbd>↑</kbd><kbd>↓</kbd> navigate</span>
                            <span><kbd>Enter</kbd> select</span>
                            <span><kbd>Esc</kbd> close</span>
                        </div>
                    </div>
                </div>
            </div>
        `;

        // Add modal to document
        document.body.insertAdjacentHTML('beforeend', modalHTML);
        
        this.searchModal = document.getElementById('search-modal');
        this.searchInput = document.getElementById('search-input');
        this.searchResults = document.getElementById('search-results');
    }

    bindEvents() {
        // Keyboard shortcuts
        document.addEventListener('keydown', (e) => {
            // Ctrl+K or Cmd+K to open search
            if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
                e.preventDefault();
                this.showSearch();
            }
            
            // Escape to close search
            if (e.key === 'Escape' && this.isVisible) {
                this.hideSearch();
            }
        });

        // Search input events
        if (this.searchInput) {
            this.searchInput.addEventListener('input', (e) => {
                this.performSearch(e.target.value);
            });

            this.searchInput.addEventListener('keydown', (e) => {
                if (e.key === 'ArrowDown') {
                    e.preventDefault();
                    this.selectNextResult();
                } else if (e.key === 'ArrowUp') {
                    e.preventDefault();
                    this.selectPreviousResult();
                } else if (e.key === 'Enter') {
                    e.preventDefault();
                    this.activateSelectedResult();
                }
            });
        }
    }

    showSearch() {
        this.isVisible = true;
        this.searchModal.style.display = 'flex';
        this.searchInput.focus();
        this.showPopularSearches();
    }

    hideSearch() {
        this.isVisible = false;
        this.searchModal.style.display = 'none';
        this.searchInput.value = '';
        this.searchResults.innerHTML = '';
    }

    showPopularSearches() {
        const popular = window.documentationSearch.getPopularSearches();
        const popularHTML = `
            <div class="search-section">
                <h4>Popular Searches</h4>
                <div class="popular-searches">
                    ${popular.map(term => 
                        `<button class="popular-search-btn" onclick="searchUI.searchForTerm('${term}')">${term}</button>`
                    ).join('')}
                </div>
            </div>
        `;
        this.searchResults.innerHTML = popularHTML;
    }

    searchForTerm(term) {
        this.searchInput.value = term;
        this.performSearch(term);
    }

    performSearch(query) {
        if (!query || query.length < 2) {
            this.showPopularSearches();
            return;
        }

        const results = window.documentationSearch.search(query);
        this.displayResults(results, query);
    }

    displayResults(results, query) {
        if (results.length === 0) {
            this.searchResults.innerHTML = `
                <div class="search-section">
                    <div class="no-results">
                        <p>No results found for "${query}"</p>
                        <p>Try different keywords or check our <a href="./guides/getting-started.html">Getting Started Guide</a></p>
                    </div>
                </div>
            `;
            return;
        }

        const groupedResults = this.groupResultsByCategory(results);
        let resultsHTML = '';

        Object.entries(groupedResults).forEach(([category, items]) => {
            resultsHTML += `
                <div class="search-section">
                    <h4>${category}</h4>
                    <div class="search-results-list">
                        ${items.map((item, index) => this.createResultHTML(item, query, index)).join('')}
                    </div>
                </div>
            `;
        });

        this.searchResults.innerHTML = resultsHTML;
    }

    groupResultsByCategory(results) {
        const grouped = {};
        results.forEach(result => {
            if (!grouped[result.category]) {
                grouped[result.category] = [];
            }
            grouped[result.category].push(result);
        });
        return grouped;
    }

    createResultHTML(item, query, index) {
        const highlightedTitle = window.documentationSearch.highlightMatches(item.title, query);
        const highlightedDescription = window.documentationSearch.highlightMatches(item.description, query);
        
        return `
            <div class="search-result-item" data-index="${index}" onclick="searchUI.navigateToResult('${item.url}')">
                <div class="result-title">${highlightedTitle}</div>
                <div class="result-description">${highlightedDescription}</div>
                <div class="result-meta">
                    <span class="result-category">${item.category}</span>
                    <span class="result-score">Relevance: ${Math.round(item.score)}%</span>
                </div>
            </div>
        `;
    }

    navigateToResult(url) {
        window.location.href = url;
    }

    selectNextResult() {
        // Implementation for keyboard navigation
        const items = this.searchResults.querySelectorAll('.search-result-item');
        if (items.length === 0) return;
        
        const selected = this.searchResults.querySelector('.search-result-item.selected');
        if (selected) {
            selected.classList.remove('selected');
            const nextItem = selected.nextElementSibling;
            if (nextItem) {
                nextItem.classList.add('selected');
            } else {
                items[0].classList.add('selected');
            }
        } else {
            items[0].classList.add('selected');
        }
    }

    selectPreviousResult() {
        const items = this.searchResults.querySelectorAll('.search-result-item');
        if (items.length === 0) return;
        
        const selected = this.searchResults.querySelector('.search-result-item.selected');
        if (selected) {
            selected.classList.remove('selected');
            const prevItem = selected.previousElementSibling;
            if (prevItem) {
                prevItem.classList.add('selected');
            } else {
                items[items.length - 1].classList.add('selected');
            }
        } else {
            items[items.length - 1].classList.add('selected');
        }
    }

    activateSelectedResult() {
        const selected = this.searchResults.querySelector('.search-result-item.selected');
        if (selected) {
            selected.click();
        }
    }
}

// Initialize search UI when document is ready
document.addEventListener('DOMContentLoaded', () => {
    window.searchUI = new SearchUI();
    
    // Add search button to navbar if it exists
    const navbar = document.querySelector('.nav-links');
    if (navbar) {
        const searchButton = document.createElement('button');
        searchButton.className = 'search-trigger';
        searchButton.innerHTML = '🔍 Search';
        searchButton.onclick = () => window.searchUI.showSearch();
        navbar.appendChild(searchButton);
    }
    
    console.log('✅ Search UI initialized');
});