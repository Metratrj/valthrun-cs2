// Mobile Navigation and Responsive Interactions
// Handles mobile menu toggles, sidebar interactions, and responsive behavior

class ResponsiveNavigation {
    constructor() {
        this.isMobile = window.innerWidth <= 768;
        this.sidebarOpen = false;
        this.mobileNavOpen = false;
        
        this.initializeResponsiveFeatures();
        this.setupEventListeners();
    }

    initializeResponsiveFeatures() {
        this.createMobileNavToggle();
        this.createSidebarBackdrop();
        this.updateResponsiveLayout();
        
        console.log('📱 Responsive navigation initialized');
    }

    createMobileNavToggle() {
        // Check if mobile toggle already exists
        if (document.querySelector('.mobile-nav-toggle')) return;

        const navbar = document.querySelector('.navbar .nav-brand');
        if (!navbar) return;

        const mobileToggle = document.createElement('button');
        mobileToggle.className = 'mobile-nav-toggle';
        mobileToggle.innerHTML = '☰';
        mobileToggle.setAttribute('aria-label', 'Toggle navigation menu');
        mobileToggle.setAttribute('aria-expanded', 'false');

        navbar.appendChild(mobileToggle);

        mobileToggle.addEventListener('click', () => {
            this.toggleMobileNav();
        });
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

    setupEventListeners() {
        // Window resize handler
        window.addEventListener('resize', () => {
            this.handleResize();
        });

        // Orientation change handler
        window.addEventListener('orientationchange', () => {
            setTimeout(() => {
                this.handleResize();
            }, 100);
        });

        // Escape key handler
        document.addEventListener('keydown', (e) => {
            if (e.key === 'Escape') {
                this.closeMobileNav();
                this.closeSidebar();
            }
        });

        // Touch gestures for mobile
        if ('ontouchstart' in window) {
            this.setupTouchGestures();
        }

        // Enhanced sidebar toggle for mobile
        const sidebarToggle = document.querySelector('.sidebar-toggle');
        if (sidebarToggle) {
            sidebarToggle.addEventListener('click', () => {
                if (this.isMobile) {
                    this.toggleSidebar();
                } else {
                    // Default behavior for desktop
                    const sidebar = document.getElementById('sidebar-nav');
                    if (sidebar) {
                        sidebar.classList.toggle('sidebar-collapsed');
                    }
                }
            });
        }

        // Auto-close mobile nav when clicking on links
        const navLinks = document.querySelectorAll('.nav-links a');
        navLinks.forEach(link => {
            link.addEventListener('click', () => {
                if (this.isMobile) {
                    this.closeMobileNav();
                }
            });
        });
    }

    setupTouchGestures() {
        let touchStartX = 0;
        let touchStartY = 0;
        let touchEndX = 0;
        let touchEndY = 0;

        document.addEventListener('touchstart', (e) => {
            touchStartX = e.changedTouches[0].screenX;
            touchStartY = e.changedTouches[0].screenY;
        });

        document.addEventListener('touchend', (e) => {
            touchEndX = e.changedTouches[0].screenX;
            touchEndY = e.changedTouches[0].screenY;
            this.handleSwipeGesture();
        });

        const handleSwipeGesture = () => {
            const deltaX = touchEndX - touchStartX;
            const deltaY = touchEndY - touchStartY;
            const minSwipeDistance = 50;

            // Horizontal swipe is longer than vertical
            if (Math.abs(deltaX) > Math.abs(deltaY) && Math.abs(deltaX) > minSwipeDistance) {
                if (deltaX > 0 && touchStartX < 50) {
                    // Swipe right from left edge - open sidebar
                    this.openSidebar();
                } else if (deltaX < 0 && this.sidebarOpen) {
                    // Swipe left when sidebar is open - close sidebar
                    this.closeSidebar();
                }
            }
        };

        this.handleSwipeGesture = handleSwipeGesture;
    }

    toggleMobileNav() {
        const navLinks = document.querySelector('.nav-links');
        const mobileToggle = document.querySelector('.mobile-nav-toggle');
        
        if (!navLinks || !mobileToggle) return;

        this.mobileNavOpen = !this.mobileNavOpen;
        
        navLinks.classList.toggle('mobile-open', this.mobileNavOpen);
        mobileToggle.setAttribute('aria-expanded', this.mobileNavOpen);
        mobileToggle.innerHTML = this.mobileNavOpen ? '✕' : '☰';

        // Prevent body scroll when mobile nav is open
        document.body.style.overflow = this.mobileNavOpen ? 'hidden' : '';
    }

    closeMobileNav() {
        const navLinks = document.querySelector('.nav-links');
        const mobileToggle = document.querySelector('.mobile-nav-toggle');
        
        if (!navLinks || !mobileToggle) return;

        this.mobileNavOpen = false;
        navLinks.classList.remove('mobile-open');
        mobileToggle.setAttribute('aria-expanded', 'false');
        mobileToggle.innerHTML = '☰';
        document.body.style.overflow = '';
    }

    toggleSidebar() {
        if (this.sidebarOpen) {
            this.closeSidebar();
        } else {
            this.openSidebar();
        }
    }

    openSidebar() {
        const sidebar = document.getElementById('sidebar-nav');
        const backdrop = document.querySelector('.sidebar-backdrop');
        
        if (!sidebar) return;

        this.sidebarOpen = true;
        sidebar.classList.add('sidebar-open');
        sidebar.classList.remove('sidebar-collapsed');
        
        if (backdrop && this.isMobile) {
            backdrop.classList.add('active');
        }

        // Prevent body scroll on mobile when sidebar is open
        if (this.isMobile) {
            document.body.style.overflow = 'hidden';
        }

        // Focus trap for accessibility
        this.trapFocus(sidebar);
    }

    closeSidebar() {
        const sidebar = document.getElementById('sidebar-nav');
        const backdrop = document.querySelector('.sidebar-backdrop');
        
        if (!sidebar) return;

        this.sidebarOpen = false;
        sidebar.classList.remove('sidebar-open');
        
        if (backdrop) {
            backdrop.classList.remove('active');
        }

        // Restore body scroll
        document.body.style.overflow = '';

        // Remove focus trap
        this.removeFocusTrap();
    }

    handleResize() {
        const wasMobile = this.isMobile;
        this.isMobile = window.innerWidth <= 768;

        // Close mobile nav and sidebar when switching to desktop
        if (wasMobile && !this.isMobile) {
            this.closeMobileNav();
            this.closeSidebar();
        }

        this.updateResponsiveLayout();
    }

    updateResponsiveLayout() {
        // Update container margins based on sidebar state
        const container = document.querySelector('.container');
        const breadcrumb = document.querySelector('.enhanced-breadcrumb');
        
        if (!container) return;

        if (this.isMobile) {
            // Mobile layout - no sidebar margins
            container.style.marginLeft = '0';
            if (breadcrumb) breadcrumb.style.marginLeft = '0';
        } else {
            // Desktop layout - restore sidebar margins
            const sidebar = document.getElementById('sidebar-nav');
            if (sidebar && !sidebar.classList.contains('sidebar-collapsed')) {
                const sidebarWidth = window.innerWidth > 1200 ? '370px' : '320px';
                container.style.marginLeft = sidebarWidth;
                if (breadcrumb) breadcrumb.style.marginLeft = sidebarWidth;
            }
        }

        // Update interactive examples layout
        this.updateExamplesLayout();
    }

    updateExamplesLayout() {
        const examples = document.querySelectorAll('.interactive-example');
        
        examples.forEach(example => {
            const content = example.querySelector('.example-content');
            if (!content) return;

            if (this.isMobile) {
                // Single column layout for mobile
                content.style.gridTemplateColumns = '1fr';
            } else {
                // Two column layout for desktop
                content.style.gridTemplateColumns = '1fr 1fr';
            }
        });
    }

    // Focus management for accessibility
    trapFocus(element) {
        const focusableElements = element.querySelectorAll(
            'a[href], button, textarea, input, select, [tabindex]:not([tabindex="-1"])'
        );
        
        if (focusableElements.length === 0) return;

        const firstElement = focusableElements[0];
        const lastElement = focusableElements[focusableElements.length - 1];

        element.addEventListener('keydown', this.handleFocusTrap);

        // Store references for cleanup
        this.focusTrapElement = element;
        this.firstFocusableElement = firstElement;
        this.lastFocusableElement = lastElement;

        // Focus first element
        firstElement.focus();
    }

    handleFocusTrap = (e) => {
        if (e.key !== 'Tab') return;

        if (e.shiftKey) {
            // Shift + Tab
            if (document.activeElement === this.firstFocusableElement) {
                e.preventDefault();
                this.lastFocusableElement.focus();
            }
        } else {
            // Tab
            if (document.activeElement === this.lastFocusableElement) {
                e.preventDefault();
                this.firstFocusableElement.focus();
            }
        }
    }

    removeFocusTrap() {
        if (this.focusTrapElement) {
            this.focusTrapElement.removeEventListener('keydown', this.handleFocusTrap);
            this.focusTrapElement = null;
            this.firstFocusableElement = null;
            this.lastFocusableElement = null;
        }
    }

    // Utility methods for responsive features
    addResponsiveClasses() {
        document.body.classList.toggle('mobile', this.isMobile);
        document.body.classList.toggle('desktop', !this.isMobile);
    }

    optimizeImagesForMobile() {
        // Lazy load images on mobile
        if (this.isMobile && 'IntersectionObserver' in window) {
            const images = document.querySelectorAll('img[data-src]');
            const imageObserver = new IntersectionObserver((entries) => {
                entries.forEach(entry => {
                    if (entry.isIntersecting) {
                        const img = entry.target;
                        img.src = img.dataset.src;
                        img.removeAttribute('data-src');
                        imageObserver.unobserve(img);
                    }
                });
            });

            images.forEach(img => imageObserver.observe(img));
        }
    }

    enhanceTooltipsForTouch() {
        // Convert hover tooltips to tap tooltips on mobile
        if (this.isMobile) {
            const tooltipElements = document.querySelectorAll('[title]');
            
            tooltipElements.forEach(element => {
                const title = element.getAttribute('title');
                element.removeAttribute('title');
                element.setAttribute('data-tooltip', title);
                
                element.addEventListener('click', (e) => {
                    this.showMobileTooltip(e.target, title);
                });
            });
        }
    }

    showMobileTooltip(element, text) {
        // Simple mobile tooltip implementation
        const tooltip = document.createElement('div');
        tooltip.className = 'mobile-tooltip';
        tooltip.textContent = text;
        tooltip.style.cssText = `
            position: absolute;
            background: rgba(0, 0, 0, 0.8);
            color: white;
            padding: 0.5rem;
            border-radius: 4px;
            font-size: 0.8rem;
            z-index: 1003;
            pointer-events: none;
        `;

        document.body.appendChild(tooltip);

        const rect = element.getBoundingClientRect();
        tooltip.style.left = rect.left + 'px';
        tooltip.style.top = (rect.bottom + 5) + 'px';

        setTimeout(() => {
            if (tooltip.parentNode) {
                tooltip.parentNode.removeChild(tooltip);
            }
        }, 2000);
    }
}

// Performance optimization for mobile
class MobilePerformanceOptimizer {
    constructor() {
        this.isLowPowerMode = false;
        this.initializeOptimizations();
    }

    initializeOptimizations() {
        // Detect low power mode or slow devices
        this.detectDeviceCapabilities();
        
        // Optimize animations for mobile
        this.optimizeAnimations();
        
        // Reduce unnecessary reflows
        this.optimizeLayout();
        
        // Optimize scroll performance
        this.optimizeScrolling();
    }

    detectDeviceCapabilities() {
        // Simple heuristic for device performance
        const userAgent = navigator.userAgent;
        const memory = navigator.deviceMemory || 4;
        const cores = navigator.hardwareConcurrency || 2;

        this.isLowPowerMode = memory < 4 || cores < 4 || 
                            /Android.*4\.|iPhone.*OS [5-9]_/.test(userAgent);

        if (this.isLowPowerMode) {
            document.body.classList.add('low-power-mode');
            console.log('📱 Low power mode detected - optimizing performance');
        }
    }

    optimizeAnimations() {
        if (this.isLowPowerMode) {
            // Disable complex animations
            const style = document.createElement('style');
            style.textContent = `
                * {
                    animation-duration: 0.01ms !important;
                    transition-duration: 0.01ms !important;
                }
            `;
            document.head.appendChild(style);
        }
    }

    optimizeLayout() {
        // Use CSS containment for better performance
        const style = document.createElement('style');
        style.textContent = `
            .component-card,
            .module-card,
            .feature-card,
            .interactive-example {
                contain: layout style;
            }
        `;
        document.head.appendChild(style);
    }

    optimizeScrolling() {
        // Add passive event listeners for touch
        document.addEventListener('touchstart', () => {}, { passive: true });
        document.addEventListener('touchmove', () => {}, { passive: true });
        
        // Optimize scroll performance
        let ticking = false;
        const updateScrollPosition = () => {
            // Batched scroll updates
            ticking = false;
        };

        window.addEventListener('scroll', () => {
            if (!ticking) {
                requestAnimationFrame(updateScrollPosition);
                ticking = true;
            }
        }, { passive: true });
    }
}

// Initialize responsive features when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
    window.responsiveNav = new ResponsiveNavigation();
    window.mobileOptimizer = new MobilePerformanceOptimizer();
    window.mobileEnhancements = new MobileEnhancements();
    
    // Load responsive CSS
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.href = './assets/responsive.css';
    document.head.appendChild(link);
    
    console.log('📱 Mobile responsive features initialized');
});

// Advanced Mobile Enhancements
class MobileEnhancements {
    constructor() {
        this.viewport = {
            width: window.innerWidth,
            height: window.innerHeight,
            orientation: window.orientation || 0
        };
        
        this.touchSupport = 'ontouchstart' in window;
        this.isIOS = /iPad|iPhone|iPod/.test(navigator.userAgent);
        this.isAndroid = /Android/.test(navigator.userAgent);
        
        this.initializeEnhancements();
    }
    
    initializeEnhancements() {
        this.setupViewportOptimization();
        this.enhanceScrollBehavior();
        this.setupAdaptiveLoading();
        this.enhanceFormInputs();
        this.setupPullToRefresh();
        this.optimizeCodeBlocks();
        this.enhanceTableResponsiveness();
        
        console.log('📱 Advanced mobile enhancements initialized');
    }
    
    setupViewportOptimization() {
        // Dynamic viewport handling for mobile browsers
        const setViewportHeight = () => {
            const vh = window.innerHeight * 0.01;
            document.documentElement.style.setProperty('--vh', `${vh}px`);
        };
        
        setViewportHeight();
        window.addEventListener('resize', setViewportHeight);
        window.addEventListener('orientationchange', () => {
            setTimeout(setViewportHeight, 100);
        });
        
        // Prevent zoom on input focus (iOS)
        if (this.isIOS) {
            const inputs = document.querySelectorAll('input, select, textarea');
            inputs.forEach(input => {
                input.addEventListener('focus', () => {
                    const viewport = document.querySelector('meta[name=viewport]');
                    if (viewport) {
                        viewport.content = 'width=device-width, initial-scale=1, maximum-scale=1';
                    }
                });
                
                input.addEventListener('blur', () => {
                    const viewport = document.querySelector('meta[name=viewport]');
                    if (viewport) {
                        viewport.content = 'width=device-width, initial-scale=1';
                    }
                });
            });
        }
    }
    
    enhanceScrollBehavior() {
        // Smooth scroll polyfill for older mobile browsers
        if (!CSS.supports('scroll-behavior', 'smooth')) {
            this.addSmoothScrollPolyfill();
        }
        
        // Prevent overscroll on iOS
        if (this.isIOS) {
            document.body.style.overscrollBehavior = 'none';
        }
        
        // Enhanced scroll-to-top functionality
        this.createScrollToTop();
    }
    
    addSmoothScrollPolyfill() {
        const links = document.querySelectorAll('a[href^="#"]');
        links.forEach(link => {
            link.addEventListener('click', (e) => {
                e.preventDefault();
                const target = document.querySelector(link.getAttribute('href'));
                if (target) {
                    target.scrollIntoView({
                        behavior: 'smooth',
                        block: 'start'
                    });
                }
            });
        });
    }
    
    createScrollToTop() {
        const scrollButton = document.createElement('button');
        scrollButton.className = 'scroll-to-top';
        scrollButton.innerHTML = '↑';
        scrollButton.setAttribute('aria-label', 'Scroll to top');
        scrollButton.style.cssText = `
            position: fixed;
            bottom: 20px;
            right: 20px;
            width: 50px;
            height: 50px;
            border-radius: 50%;
            background: var(--color-primary, #667eea);
            color: white;
            border: none;
            font-size: 20px;
            cursor: pointer;
            opacity: 0;
            visibility: hidden;
            transition: all 0.3s ease;
            z-index: var(--z-tooltip, 1005);
            box-shadow: 0 4px 12px rgba(0,0,0,0.15);
        `;
        
        document.body.appendChild(scrollButton);
        
        let scrollTimer = null;
        window.addEventListener('scroll', () => {
            clearTimeout(scrollTimer);
            scrollTimer = setTimeout(() => {
                if (window.pageYOffset > 300) {
                    scrollButton.style.opacity = '1';
                    scrollButton.style.visibility = 'visible';
                } else {
                    scrollButton.style.opacity = '0';
                    scrollButton.style.visibility = 'hidden';
                }
            }, 10);
        }, { passive: true });
        
        scrollButton.addEventListener('click', () => {
            window.scrollTo({ top: 0, behavior: 'smooth' });
        });
    }
    
    setupAdaptiveLoading() {
        // Intersection Observer for lazy loading
        if ('IntersectionObserver' in window) {
            const observerOptions = {
                rootMargin: '50px 0px',
                threshold: 0.1
            };
            
            const contentObserver = new IntersectionObserver((entries) => {
                entries.forEach(entry => {
                    if (entry.isIntersecting) {
                        this.loadContent(entry.target);
                        contentObserver.unobserve(entry.target);
                    }
                });
            }, observerOptions);
            
            // Observe heavy content sections
            const heavyContent = document.querySelectorAll(
                '.interactive-example, .mermaid, .code-example, .memory-layout'
            );
            heavyContent.forEach(element => {
                contentObserver.observe(element);
            });
        }
    }
    
    loadContent(element) {
        // Progressive enhancement for heavy content
        if (element.classList.contains('mermaid')) {
            // Trigger Mermaid rendering
            if (window.mermaidIntegration) {
                window.mermaidIntegration.processExistingDiagrams();
            }
        }
        
        if (element.classList.contains('interactive-example')) {
            // Lazy load interactive examples
            element.classList.add('loaded');
        }
    }
    
    enhanceFormInputs() {
        // Better mobile form experience
        const inputs = document.querySelectorAll('input, textarea, select');
        inputs.forEach(input => {
            // Add appropriate input modes
            if (input.type === 'email') {
                input.setAttribute('inputmode', 'email');
            } else if (input.type === 'tel') {
                input.setAttribute('inputmode', 'tel');
            } else if (input.type === 'number') {
                input.setAttribute('inputmode', 'numeric');
            }
            
            // Enhance search inputs
            if (input.type === 'search' || input.className.includes('search')) {
                input.setAttribute('inputmode', 'search');
                input.setAttribute('autocomplete', 'off');
                input.setAttribute('autocorrect', 'off');
                input.setAttribute('spellcheck', 'false');
            }
        });
    }
    
    setupPullToRefresh() {
        // Simple pull-to-refresh for mobile
        if (!this.touchSupport) return;
        
        let startY = 0;
        let currentY = 0;
        let isPulling = false;
        
        document.addEventListener('touchstart', (e) => {
            if (window.pageYOffset === 0) {
                startY = e.touches[0].clientY;
                isPulling = true;
            }
        }, { passive: true });
        
        document.addEventListener('touchmove', (e) => {
            if (!isPulling) return;
            
            currentY = e.touches[0].clientY;
            const pullDistance = currentY - startY;
            
            if (pullDistance > 100 && window.pageYOffset === 0) {
                this.showPullToRefreshIndicator();
            }
        }, { passive: true });
        
        document.addEventListener('touchend', () => {
            if (isPulling && currentY - startY > 100) {
                this.triggerRefresh();
            }
            isPulling = false;
            this.hidePullToRefreshIndicator();
        });
    }
    
    showPullToRefreshIndicator() {
        if (document.querySelector('.pull-to-refresh')) return;
        
        const indicator = document.createElement('div');
        indicator.className = 'pull-to-refresh';
        indicator.innerHTML = '🔄 Release to refresh';
        indicator.style.cssText = `
            position: fixed;
            top: -50px;
            left: 50%;
            transform: translateX(-50%);
            padding: 10px 20px;
            background: var(--color-primary, #667eea);
            color: white;
            border-radius: 20px;
            font-size: 14px;
            z-index: var(--z-tooltip, 1005);
            transition: top 0.3s ease;
        `;
        
        document.body.appendChild(indicator);
        
        setTimeout(() => {
            indicator.style.top = '20px';
        }, 10);
    }
    
    hidePullToRefreshIndicator() {
        const indicator = document.querySelector('.pull-to-refresh');
        if (indicator) {
            indicator.style.top = '-50px';
            setTimeout(() => {
                if (indicator.parentNode) {
                    indicator.parentNode.removeChild(indicator);
                }
            }, 300);
        }
    }
    
    triggerRefresh() {
        // Simple page refresh - can be enhanced with specific refresh logic
        setTimeout(() => {
            window.location.reload();
        }, 500);
    }
    
    optimizeCodeBlocks() {
        // Enhance code blocks for mobile
        const codeBlocks = document.querySelectorAll('.code-example, .code-block, pre');
        codeBlocks.forEach(block => {
            // Add horizontal scroll hint
            if (block.scrollWidth > block.clientWidth) {
                block.classList.add('scrollable-content');
                
                // Add scroll indicator
                const indicator = document.createElement('div');
                indicator.className = 'scroll-indicator';
                indicator.innerHTML = '← Scroll →';
                indicator.style.cssText = `
                    position: absolute;
                    top: 10px;
                    right: 10px;
                    background: rgba(0,0,0,0.7);
                    color: white;
                    padding: 4px 8px;
                    border-radius: 12px;
                    font-size: 11px;
                    opacity: 0.7;
                    pointer-events: none;
                `;
                
                if (block.style.position !== 'absolute' && block.style.position !== 'relative') {
                    block.style.position = 'relative';
                }
                block.appendChild(indicator);
                
                // Hide indicator after first scroll
                let hasScrolled = false;
                block.addEventListener('scroll', () => {
                    if (!hasScrolled) {
                        indicator.style.opacity = '0';
                        hasScrolled = true;
                    }
                }, { passive: true });
            }
        });
    }
    
    enhanceTableResponsiveness() {
        // Make tables more mobile-friendly
        const tables = document.querySelectorAll('table');
        tables.forEach(table => {
            if (!table.closest('.table-responsive')) {
                const wrapper = document.createElement('div');
                wrapper.className = 'table-responsive';
                table.parentNode.insertBefore(wrapper, table);
                wrapper.appendChild(table);
                
                // Add scroll hint for tables
                if (table.offsetWidth > wrapper.offsetWidth) {
                    wrapper.classList.add('has-horizontal-scroll');
                }
            }
        });
    }
}

// Export for potential module usage
if (typeof module !== 'undefined' && module.exports) {
    module.exports = { ResponsiveNavigation, MobilePerformanceOptimizer };
}