// Valthrun-CS2 Documentation Navigation System
// Enhanced navigation with hierarchical structure and dynamic breadcrumbs

class DocumentationNavigation {
    constructor() {
        this.currentPath = window.location.pathname;
        this.navStructure = this.buildNavigationStructure();
        this.isInitialized = false;
        
        this.initializeNavigation();
    }

    buildNavigationStructure() {
        return {
            'Home': {
                url: './index.html',
                icon: '🏠',
                children: {}
            },
            'API Documentation': {
                url: './api/index.html',
                icon: '🔧',
                children: {
                    'CS2 Core': {
                        url: './api/cs2/index.html',
                        icon: '🎯',
                        featured: true,
                        children: {
                            'Entity System': { 
                                url: './api/cs2/index.html#entity-system', 
                                icon: '👥'
                            },
                            'Schema System': { 
                                url: './api/cs2/index.html#schema-system', 
                                icon: '📋'
                            },
                            'State Management': { 
                                url: './api/cs2/index.html#state-management', 
                                icon: '⚡'
                            }
                        }
                    },
                    'Controller': {
                        url: './api/controller/index.html',
                        icon: '🎮',
                        children: {
                            'ESP System': { url: './api/controller/index.html#esp-system', icon: '👁️' },
                            'Trigger Bot': { url: './api/controller/index.html#trigger-bot', icon: '🎯' },
                            'Settings': { url: './api/controller/index.html#settings', icon: '⚙️' }
                        }
                    },
                    'Overlay': {
                        url: './api/overlay/index.html',
                        icon: '🎨',
                        children: {
                            'Renderer': { url: './api/overlay/index.html#renderer', icon: '🖼️' },
                            'Font System': { url: './api/overlay/index.html#font-system', icon: '🔤' },
                            'Geometry': { url: './api/overlay/index.html#geometry', icon: '📐' }
                        }
                    },
                    'Radar System': {
                        url: './api/radar/index.html',
                        icon: '📡',
                        children: {
                            'Server': { url: './api/radar/index.html#server', icon: '🖥️' },
                            'Client': { url: './api/radar/index.html#client', icon: '💻' },
                            'Protocol': { url: './api/radar/index.html#protocol', icon: '📡' }
                        }
                    },
                    'Utilities': {
                        url: './api/utils/index.html',
                        icon: '🛠️',
                        children: {
                            'State Registry': { url: './api/utils/index.html#state-registry', icon: '📊' },
                            'Schema Provider': { url: './api/utils/index.html#schema-provider', icon: '🏗️' }
                        }
                    }
                }
            },
            'Guides': {
                url: './guides/getting-started.html',
                icon: '📚',
                children: {
                    'Getting Started': { url: './guides/getting-started.html', icon: '🚀' },
                    'Development Setup': { url: './guides/development-setup/index.html', icon: '🛠️' },
                    'Memory Management': { url: './guides/memory-management/index.html', icon: '🧠' },
                    'Troubleshooting': { url: './guides/troubleshooting/index.html', icon: '🔧' },
                    'CS2 Internals': { 
                        url: './guides/cs2-internals/index.html', 
                        icon: '🔬',
                        children: {
                            'Memory Layout': { url: './guides/cs2-internals/index.html#memory-layout', icon: '🧠' },
                            'Entity System': { url: './guides/cs2-internals/index.html#entity-system', icon: '👥' },
                            'Offsets & Signatures': { url: './guides/cs2-internals/index.html#offsets-signatures', icon: '📍' }
                        }
                    },
                    'Architecture': { 
                        url: './guides/architecture/index.html', 
                        icon: '🏗️',
                        children: {
                            'System Design': { url: './guides/architecture/index.html#system-design', icon: '📐' },
                            'Module Dependencies': { url: './guides/architecture/index.html#dependencies', icon: '🔗' },
                            'Performance': { url: './guides/architecture/index.html#performance', icon: '⚡' }
                        }
                    }
                }
            },
            'Examples': {
                url: './examples/basic-examples.html',
                icon: '💡',
                children: {
                    'Basic Examples': { url: './examples/basic-examples.html', icon: '📝' },
                    'Interactive Examples': { url: './examples/interactive-examples.html', icon: '🚀' }
                }
            }
        };
    }

    initializeNavigation() {
        this.createSidebarNavigation();
        this.enhanceBreadcrumbs();
        this.setupNavigationInteractions();
        this.highlightCurrentPage();
        this.isInitialized = true;
        console.log('✅ Navigation system initialized');
    }

    createSidebarNavigation() {
        // Check if sidebar already exists
        if (document.getElementById('sidebar-nav')) return;

        const sidebar = document.createElement('div');
        sidebar.id = 'sidebar-nav';
        sidebar.className = 'sidebar-navigation';
        sidebar.innerHTML = this.generateSidebarHTML();

        // Insert sidebar after navbar
        const navbar = document.querySelector('.navbar');
        if (navbar) {
            navbar.parentNode.insertBefore(sidebar, navbar.nextSibling);
        }

        // Add styles for sidebar
        this.addSidebarStyles();
    }

    generateSidebarHTML() {
        let html = '<div class="sidebar-content">';
        html += '<div class="sidebar-header">';
        html += '<h3>📚 Documentation</h3>';
        html += '<button class="sidebar-toggle" aria-label="Toggle sidebar">☰</button>';
        html += '</div>';
        html += '<nav class="sidebar-nav">';
        html += this.generateNavTree(this.navStructure, 0);
        html += '</nav>';
        html += '</div>';
        return html;
    }

    generateNavTree(structure, level) {
        let html = '<ul class="nav-level-' + level + '">';
        
        for (const [title, item] of Object.entries(structure)) {
            const hasChildren = item.children && Object.keys(item.children).length > 0;
            const isActive = this.isActivePage(item.url);
            const isFeatured = item.featured || false;
            
            html += '<li class="nav-item' + (isActive ? ' active' : '') + (isFeatured ? ' featured' : '') + '">';
            
            if (hasChildren) {
                html += '<div class="nav-toggle" data-target="nav-' + this.slugify(title) + '">';
                html += '<span class="nav-icon">' + (item.icon || '📄') + '</span>';
                html += '<span class="nav-title">' + title + '</span>';
                html += '<span class="nav-arrow">▶</span>';
                html += '</div>';
                html += '<div class="nav-children" id="nav-' + this.slugify(title) + '">';
                html += this.generateNavTree(item.children, level + 1);
                html += '</div>';
            } else {
                html += '<a href="' + this.normalizeUrl(item.url) + '" class="nav-link">';
                html += '<span class="nav-icon">' + (item.icon || '📄') + '</span>';
                html += '<span class="nav-title">' + title + '</span>';
                html += '</a>';
            }
            
            html += '</li>';
        }
        
        html += '</ul>';
        return html;
    }

    enhanceBreadcrumbs() {
        const breadcrumbContainer = document.querySelector('.breadcrumb');
        if (!breadcrumbContainer) return;

        const path = this.getCurrentPath();
        const breadcrumbs = this.generateBreadcrumbs(path);
        
        breadcrumbContainer.innerHTML = breadcrumbs;
        breadcrumbContainer.classList.add('enhanced-breadcrumb');
    }

    generateBreadcrumbs(pathSegments) {
        let html = '';
        let currentPath = '';
        
        // Always start with Home
        html += '<a href="./index.html" class="breadcrumb-item">🏠 Home</a>';
        
        for (let i = 0; i < pathSegments.length; i++) {
            const segment = pathSegments[i];
            currentPath += (i === 0 ? '' : '/') + segment;
            
            if (i < pathSegments.length - 1) {
                const url = this.getUrlForPath(currentPath);
                html += ' <span class="breadcrumb-separator">></span> ';
                html += '<a href="' + url + '" class="breadcrumb-item">' + this.formatSegmentTitle(segment) + '</a>';
            } else {
                html += ' <span class="breadcrumb-separator">></span> ';
                html += '<span class="breadcrumb-current">' + this.formatSegmentTitle(segment) + '</span>';
            }
        }
        
        return html;
    }

    setupNavigationInteractions() {
        // Sidebar toggle functionality
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('sidebar-toggle')) {
                this.toggleSidebar();
            }
            
            if (e.target.closest('.nav-toggle')) {
                const toggle = e.target.closest('.nav-toggle');
                const target = toggle.getAttribute('data-target');
                this.toggleNavSection(target);
            }
        });

        // Auto-expand active sections
        this.expandActiveNavSections();
        
        // Add scroll spy for long pages
        this.setupScrollSpy();
    }

    toggleSidebar() {
        const sidebar = document.getElementById('sidebar-nav');
        if (!sidebar) return;
        
        const isMobile = window.innerWidth <= 768;
        
        if (isMobile) {
            // Mobile behavior
            const isOpen = sidebar.classList.contains('sidebar-open');
            const backdrop = document.querySelector('.sidebar-backdrop');
            
            if (isOpen) {
                sidebar.classList.remove('sidebar-open');
                if (backdrop) backdrop.classList.remove('active');
                document.body.style.overflow = '';
            } else {
                sidebar.classList.add('sidebar-open');
                if (backdrop) {
                    backdrop.classList.add('active');
                } else {
                    this.createSidebarBackdrop();
                }
                document.body.style.overflow = 'hidden';
            }
        } else {
            // Desktop behavior
            const isHidden = document.body.classList.contains('sidebar-hidden');
            
            if (isHidden) {
                document.body.classList.remove('sidebar-hidden');
            } else {
                document.body.classList.add('sidebar-hidden');
            }
        }
    }

    toggleNavSection(targetId) {
        const target = document.getElementById(targetId);
        const toggle = document.querySelector(`[data-target="${targetId}"]`);
        
        if (target && toggle) {
            const isExpanded = target.classList.contains('expanded');
            target.classList.toggle('expanded');
            
            const arrow = toggle.querySelector('.nav-arrow');
            if (arrow) {
                arrow.textContent = isExpanded ? '▶' : '▼';
            }
        }
    }

    expandActiveNavSections() {
        // Find and expand all parent sections of active items
        const activeItems = document.querySelectorAll('.nav-item.active');
        activeItems.forEach(item => {
            let parent = item.closest('.nav-children');
            while (parent) {
                parent.classList.add('expanded');
                const toggle = document.querySelector(`[data-target="${parent.id}"]`);
                if (toggle) {
                    const arrow = toggle.querySelector('.nav-arrow');
                    if (arrow) arrow.textContent = '▼';
                }
                parent = parent.parentElement.closest('.nav-children');
            }
        });
    }

    setupScrollSpy() {
        // Add scroll spy for section highlighting
        const sections = document.querySelectorAll('h3[id], h4[id]');
        if (sections.length === 0) return;

        const observer = new IntersectionObserver((entries) => {
            entries.forEach(entry => {
                if (entry.isIntersecting) {
                    this.highlightSectionInNav(entry.target.id);
                }
            });
        }, { threshold: 0.7 });

        sections.forEach(section => observer.observe(section));
    }

    highlightCurrentPage() {
        const currentUrl = this.normalizeCurrentUrl();
        const navLinks = document.querySelectorAll('.nav-link');
        
        navLinks.forEach(link => {
            const linkUrl = this.normalizeUrl(link.getAttribute('href'));
            if (linkUrl === currentUrl) {
                link.closest('.nav-item').classList.add('active');
            }
        });
    }

    addSidebarStyles() {
        // Styles are now handled in main CSS files
        // This method sets up event listeners for sidebar functionality
        const sidebar = document.getElementById('sidebar-nav');
        if (!sidebar) return;
        
        // Add event listeners for collapsible navigation
        const toggleButtons = sidebar.querySelectorAll('.nav-toggle');
        toggleButtons.forEach(button => {
            button.addEventListener('click', (e) => {
                e.preventDefault();
                const targetId = button.getAttribute('data-target');
                const target = document.getElementById(targetId);
                
                if (target) {
                    const isExpanded = target.classList.contains('expanded');
                    
                    if (isExpanded) {
                        target.classList.remove('expanded');
                        button.classList.remove('expanded');
                        button.setAttribute('aria-expanded', 'false');
                    } else {
                        target.classList.add('expanded');
                        button.classList.add('expanded');
                        button.setAttribute('aria-expanded', 'true');
                    }
                }
            });
        });
        
        // Handle sidebar toggle button
        const sidebarToggle = sidebar.querySelector('.sidebar-toggle');
        if (sidebarToggle) {
            sidebarToggle.addEventListener('click', () => {
                this.toggleSidebar();
            });
        }
        
        // Create backdrop for mobile
        this.createSidebarBackdrop();
    }
    
    createSidebarBackdrop() {
        // Check if backdrop already exists
        if (document.querySelector('.sidebar-backdrop')) return;
        
        const backdrop = document.createElement('div');
        backdrop.className = 'sidebar-backdrop';
        document.body.appendChild(backdrop);
        
        backdrop.addEventListener('click', () => {
            this.closeSidebar();
        });
    }
    
    closeSidebar() {
        const sidebar = document.getElementById('sidebar-nav');
        const backdrop = document.querySelector('.sidebar-backdrop');
        
        if (sidebar) sidebar.classList.remove('sidebar-open');
        if (backdrop) backdrop.classList.remove('active');
        document.body.style.overflow = '';
    }
            
            .sidebar-content {
                padding: 1rem;
            }
            
            .sidebar-header {
                display: flex;
                justify-content: space-between;
                align-items: center;
                margin-bottom: 1rem;
                padding-bottom: 1rem;
                border-bottom: 1px solid #333;
            }
            
            .sidebar-header h3 {
                color: #ffd700;
                margin: 0;
                font-size: 1.2rem;
            }
            
            .sidebar-toggle {
                background: none;
                border: none;
                color: #ffd700;
                font-size: 1.2rem;
                cursor: pointer;
                padding: 0.5rem;
                border-radius: 4px;
                transition: background-color 0.2s ease;
            }
            
            .sidebar-toggle:hover {
                background-color: rgba(255, 215, 0, 0.1);
            }
            
            .sidebar-nav ul {
                list-style: none;
                margin: 0;
                padding: 0;
            }
            
            .nav-item {
                margin-bottom: 0.25rem;
            }
            
            .nav-item.featured {
                background: linear-gradient(90deg, rgba(255, 215, 0, 0.1), transparent);
                border-radius: 6px;
                border-left: 3px solid #ffd700;
            }
            
            .nav-toggle, .nav-link {
                display: flex;
                align-items: center;
                padding: 0.75rem;
                color: #e0e0e0;
                text-decoration: none;
                border-radius: 6px;
                transition: all 0.2s ease;
                cursor: pointer;
                user-select: none;
            }
            
            .nav-toggle:hover, .nav-link:hover {
                background-color: rgba(255, 255, 255, 0.1);
                color: #ffd700;
            }
            
            .nav-item.active > .nav-link {
                background-color: rgba(255, 215, 0, 0.2);
                color: #ffd700;
                font-weight: 600;
            }
            
            .nav-icon {
                width: 1.5rem;
                text-align: center;
                margin-right: 0.75rem;
            }
            
            .nav-title {
                flex: 1;
                font-size: 0.9rem;
            }
            
            .nav-arrow {
                font-size: 0.8rem;
                transition: transform 0.2s ease;
            }
            
            .nav-children {
                max-height: 0;
                overflow: hidden;
                transition: max-height 0.3s ease;
                margin-left: 1rem;
                border-left: 1px solid #333;
                padding-left: 0.5rem;
            }
            
            .nav-children.expanded {
                max-height: 1000px;
            }
            
            .nav-level-1 .nav-link {
                padding: 0.5rem 0.75rem;
                font-size: 0.85rem;
            }
            
            .nav-level-2 .nav-link {
                padding: 0.4rem 0.75rem;
                font-size: 0.8rem;
            }
            
            .enhanced-breadcrumb {
                background: rgba(255, 255, 255, 0.05);
                padding: 1rem;
                border-radius: 8px;
                margin-bottom: 1.5rem;
                margin-left: 320px;
                transition: margin-left 0.3s ease;
            }
            
            .sidebar-navigation.sidebar-collapsed ~ .container .enhanced-breadcrumb {
                margin-left: 70px;
            }
            
            .breadcrumb-item {
                color: #007bff;
                text-decoration: none;
                transition: color 0.2s ease;
            }
            
            .breadcrumb-item:hover {
                color: #ffd700;
            }
            
            .breadcrumb-current {
                color: #ffd700;
                font-weight: 600;
            }
            
            .breadcrumb-separator {
                color: #666;
                margin: 0 0.5rem;
            }
            
            /* Content adjustment for sidebar */
            .container {
                margin-left: 320px;
                transition: margin-left 0.3s ease;
            }
            
            .sidebar-navigation.sidebar-collapsed ~ .container {
                margin-left: 70px;
            }
            
            /* Mobile responsiveness */
            @media (max-width: 768px) {
                .sidebar-navigation {
                    transform: translateX(-100%);
                    width: 100%;
                }
                
                .sidebar-navigation.sidebar-open {
                    transform: translateX(0);
                }
                
                .container {
                    margin-left: 0;
                }
                
                .enhanced-breadcrumb {
                    margin-left: 0;
                }
            }
        `;
        
        document.head.appendChild(styles);
    }

    // Utility methods
    getCurrentPath() {
        const path = window.location.pathname;
        const segments = path.split('/').filter(segment => segment && segment !== 'index.html');
        
        // Convert file paths to logical segments
        const logicalSegments = [];
        if (segments.includes('api')) {
            logicalSegments.push('API');
            if (segments.includes('cs2')) logicalSegments.push('CS2 Core');
            if (segments.includes('controller')) logicalSegments.push('Controller');
            if (segments.includes('overlay')) logicalSegments.push('Overlay');
            if (segments.includes('radar')) logicalSegments.push('Radar');
        }
        if (segments.includes('guides')) {
            logicalSegments.push('Guides');
            if (segments.includes('getting-started')) logicalSegments.push('Getting Started');
            if (segments.includes('cs2-internals')) logicalSegments.push('CS2 Internals');
            if (segments.includes('architecture')) logicalSegments.push('Architecture');
        }
        if (segments.includes('examples')) {
            logicalSegments.push('Examples');
        }
        
        return logicalSegments;
    }

    isActivePage(url) {
        const currentUrl = this.normalizeCurrentUrl();
        const pageUrl = this.normalizeUrl(url);
        return currentUrl === pageUrl;
    }

    normalizeCurrentUrl() {
        return window.location.pathname.replace(/\/$/, '') || '/';
    }

    normalizeUrl(url) {
        if (!url) return '';
        return url.replace(/^\.\//, '').replace(/\/$/, '') || '/';
    }

    slugify(text) {
        return text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/(^-|-$)/g, '');
    }

    formatSegmentTitle(segment) {
        return segment.replace(/-/g, ' ').replace(/\b\w/g, l => l.toUpperCase());
    }

    getUrlForPath(path) {
        // This is a simplified mapping - in a real implementation,
        // you'd have a more sophisticated path-to-URL mapping
        const pathMappings = {
            'api': './api/index.html',
            'api/cs2': './api/cs2/index.html',
            'guides': './guides/getting-started.html',
            'examples': './examples/basic-examples.html'
        };
        
        return pathMappings[path] || '#';
    }
}

// Initialize navigation when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
    window.docNavigation = new DocumentationNavigation();
});

// Export for potential module usage
if (typeof module !== 'undefined' && module.exports) {
    module.exports = DocumentationNavigation;
}