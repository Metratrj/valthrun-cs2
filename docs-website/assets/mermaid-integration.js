// Mermaid.js Integration for Valthrun-CS2 Documentation
// Provides comprehensive diagram rendering capabilities

class MermaidIntegration {
    constructor() {
        this.mermaidInitialized = false;
        this.diagramCount = 0;
        this.config = {
            startOnLoad: false,
            theme: 'default',
            themeVariables: {
                primaryColor: '#667eea',
                primaryTextColor: '#333',
                primaryBorderColor: '#667eea',
                lineColor: '#764ba2',
                secondaryColor: '#f8f9fa',
                tertiaryColor: '#e9ecef',
                background: '#ffffff',
                mainBkg: '#ffffff',
                secondBkg: '#f8f9fa',
                tertiaryBkg: '#e9ecef'
            },
            flowchart: {
                useMaxWidth: true,
                htmlLabels: true,
                curve: 'basis'
            },
            sequence: {
                useMaxWidth: true,
                diagramMarginX: 50,
                diagramMarginY: 10,
                actorMargin: 50,
                width: 150,
                height: 65,
                boxMargin: 10,
                boxTextMargin: 5,
                noteMargin: 10,
                messageMargin: 35
            },
            gantt: {
                useMaxWidth: true,
                leftPadding: 75,
                gridLineStartPadding: 35,
                fontSize: 11,
                sectionFontSize: 11,
                numberSectionStyles: 4
            }
        };
        
        this.initializeMermaid();
    }

    async initializeMermaid() {
        try {
            // Load Mermaid.js from CDN
            await this.loadMermaidLibrary();
            
            // Initialize with custom config
            mermaid.initialize(this.config);
            
            this.mermaidInitialized = true;
            console.log('✅ Mermaid.js initialized successfully');
            
            // Process existing diagrams
            this.processExistingDiagrams();
            
            // Set up mutation observer for dynamic content
            this.setupDynamicDiagramDetection();
            
        } catch (error) {
            console.error('❌ Failed to initialize Mermaid.js:', error);
        }
    }

    async loadMermaidLibrary() {
        return new Promise((resolve, reject) => {
            // Check if Mermaid is already loaded
            if (window.mermaid) {
                resolve();
                return;
            }

            const script = document.createElement('script');
            script.src = 'https://cdn.jsdelivr.net/npm/mermaid@10.6.1/dist/mermaid.min.js';
            script.onload = () => {
                console.log('📦 Mermaid.js library loaded from CDN');
                resolve();
            };
            script.onerror = () => {
                reject(new Error('Failed to load Mermaid.js from CDN'));
            };
            
            document.head.appendChild(script);
        });
    }

    processExistingDiagrams() {
        // Process code blocks with mermaid class
        const mermaidBlocks = document.querySelectorAll('code.mermaid, .mermaid, pre.mermaid');
        
        mermaidBlocks.forEach((block, index) => {
            this.renderDiagram(block, index);
        });

        // Process architecture diagrams
        this.enhanceArchitectureDiagrams();
    }

    renderDiagram(element, index) {
        try {
            const diagramId = `mermaid-diagram-${this.diagramCount++}`;
            const diagramText = element.textContent.trim();
            
            // Create container for the diagram
            const container = document.createElement('div');
            container.className = 'mermaid-container';
            container.innerHTML = `
                <div class="diagram-header">
                    <h4>📊 System Diagram</h4>
                    <div class="diagram-controls">
                        <button class="btn-zoom-in" title="Zoom In">🔍+</button>
                        <button class="btn-zoom-out" title="Zoom Out">🔍-</button>
                        <button class="btn-fullscreen" title="Fullscreen">⛶</button>
                        <button class="btn-download" title="Download SVG">💾</button>
                    </div>
                </div>
                <div id="${diagramId}" class="mermaid-diagram"></div>
                <div class="diagram-source">
                    <details>
                        <summary>View Source</summary>
                        <pre><code>${this.escapeHtml(diagramText)}</code></pre>
                    </details>
                </div>
            `;

            // Replace original element
            element.parentNode.replaceChild(container, element);

            // Render with Mermaid
            if (this.mermaidInitialized) {
                mermaid.render(diagramId, diagramText)
                    .then(({ svg, bindFunctions }) => {
                        const diagramDiv = document.getElementById(diagramId);
                        diagramDiv.innerHTML = svg;
                        
                        // Bind any interactive functions
                        if (bindFunctions) {
                            bindFunctions(diagramDiv);
                        }
                        
                        // Add interactivity
                        this.addDiagramInteractivity(container, diagramId);
                    })
                    .catch(error => {
                        console.error(`Failed to render diagram ${diagramId}:`, error);
                        this.showDiagramError(diagramId, error);
                    });
            }

        } catch (error) {
            console.error('Error processing diagram:', error);
        }
    }

    enhanceArchitectureDiagrams() {
        // Convert text-based architecture diagrams to Mermaid
        const architectureDivs = document.querySelectorAll('.architecture-diagram');
        
        architectureDivs.forEach(div => {
            const content = div.textContent.trim();
            
            // Check if it's already a diagram or plain text
            if (content && !content.includes('graph') && !content.includes('flowchart')) {
                // Convert to Mermaid format
                const mermaidDiagram = this.convertToMermaidFlowchart(content);
                if (mermaidDiagram) {
                    div.innerHTML = `<pre class="mermaid">${mermaidDiagram}</pre>`;
                    this.processExistingDiagrams(); // Re-process
                }
            }
        });
    }

    convertToMermaidFlowchart(textContent) {
        // Simple conversion for common patterns
        // This is a basic implementation - could be enhanced based on specific needs
        
        if (textContent.includes('CS2 Game Process') && textContent.includes('Memory Reader')) {
            return `
flowchart TD
    A[CS2 Game Process] --> B[Memory Reader]
    B --> C[Schema Parser]
    C --> D[Entity List]
    D --> E[Player Entities]
    D --> F[Weapon Entities]
    D --> G[Bomb Entity]
    
    H[Enhancement System] --> I[ESP Enhancement]
    H --> J[Trigger Bot]
    H --> K[Radar Client]
    
    E --> I
    F --> J
    G --> K
    
    style A fill:#667eea,stroke:#333,stroke-width:2px,color:#fff
    style H fill:#764ba2,stroke:#333,stroke-width:2px,color:#fff
    style I fill:#28a745,stroke:#333,stroke-width:2px,color:#fff
    style J fill:#ffc107,stroke:#333,stroke-width:2px,color:#000
    style K fill:#dc3545,stroke:#333,stroke-width:2px,color:#fff
            `;
        }

        // Add more conversion patterns as needed
        return null;
    }

    addDiagramInteractivity(container, diagramId) {
        const controls = container.querySelector('.diagram-controls');
        const diagram = container.querySelector(`#${diagramId}`);
        
        if (!controls || !diagram) return;

        let zoomLevel = 1;
        const zoomStep = 0.2;

        // Zoom In
        controls.querySelector('.btn-zoom-in')?.addEventListener('click', () => {
            zoomLevel += zoomStep;
            diagram.style.transform = `scale(${zoomLevel})`;
            diagram.style.transformOrigin = 'center';
        });

        // Zoom Out
        controls.querySelector('.btn-zoom-out')?.addEventListener('click', () => {
            zoomLevel = Math.max(0.2, zoomLevel - zoomStep);
            diagram.style.transform = `scale(${zoomLevel})`;
            diagram.style.transformOrigin = 'center';
        });

        // Fullscreen
        controls.querySelector('.btn-fullscreen')?.addEventListener('click', () => {
            this.toggleFullscreen(container);
        });

        // Download SVG
        controls.querySelector('.btn-download')?.addEventListener('click', () => {
            this.downloadDiagramSvg(diagram, diagramId);
        });
    }

    toggleFullscreen(container) {
        if (container.classList.contains('fullscreen')) {
            container.classList.remove('fullscreen');
            document.body.style.overflow = '';
        } else {
            container.classList.add('fullscreen');
            document.body.style.overflow = 'hidden';
            
            // ESC key handler
            const escHandler = (e) => {
                if (e.key === 'Escape') {
                    container.classList.remove('fullscreen');
                    document.body.style.overflow = '';
                    document.removeEventListener('keydown', escHandler);
                }
            };
            document.addEventListener('keydown', escHandler);
        }
    }

    downloadDiagramSvg(diagram, filename) {
        const svg = diagram.querySelector('svg');
        if (!svg) return;

        // Create download link
        const serializer = new XMLSerializer();
        const svgString = serializer.serializeToString(svg);
        const blob = new Blob([svgString], { type: 'image/svg+xml' });
        const url = URL.createObjectURL(blob);

        const link = document.createElement('a');
        link.href = url;
        link.download = `${filename}.svg`;
        document.body.appendChild(link);
        link.click();
        document.body.removeChild(link);
        URL.revokeObjectURL(url);
    }

    setupDynamicDiagramDetection() {
        // Watch for dynamically added content
        const observer = new MutationObserver((mutations) => {
            mutations.forEach((mutation) => {
                mutation.addedNodes.forEach((node) => {
                    if (node.nodeType === Node.ELEMENT_NODE) {
                        const mermaidElements = node.querySelectorAll?.('code.mermaid, .mermaid, pre.mermaid');
                        if (mermaidElements?.length > 0) {
                            mermaidElements.forEach((element, index) => {
                                this.renderDiagram(element, index);
                            });
                        }
                    }
                });
            });
        });

        observer.observe(document.body, {
            childList: true,
            subtree: true
        });
    }

    showDiagramError(diagramId, error) {
        const container = document.getElementById(diagramId);
        if (container) {
            container.innerHTML = `
                <div class="diagram-error">
                    <h4>⚠️ Diagram Rendering Error</h4>
                    <p>Failed to render diagram: ${error.message}</p>
                    <details>
                        <summary>Error Details</summary>
                        <pre>${error.stack || error.toString()}</pre>
                    </details>
                </div>
            `;
        }
    }

    escapeHtml(text) {
        const div = document.createElement('div');
        div.textContent = text;
        return div.innerHTML;
    }

    // Public API methods
    renderCustomDiagram(element, diagramText) {
        if (!this.mermaidInitialized) {
            console.warn('Mermaid not initialized yet');
            return;
        }
        
        this.renderDiagram(element, this.diagramCount);
    }

    addArchitectureDiagram(containerId, diagramDefinition) {
        const container = document.getElementById(containerId);
        if (!container) {
            console.error(`Container ${containerId} not found`);
            return;
        }

        const diagramElement = document.createElement('div');
        diagramElement.className = 'mermaid';
        diagramElement.textContent = diagramDefinition;
        
        container.appendChild(diagramElement);
        this.renderDiagram(diagramElement, this.diagramCount);
    }
}

// Initialize Mermaid integration when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
    window.mermaidIntegration = new MermaidIntegration();
});

// Export for potential module usage
if (typeof module !== 'undefined' && module.exports) {
    module.exports = MermaidIntegration;
}