// Interactive Examples Engine for Valthrun-CS2 Documentation
// Simulates code execution and provides interactive learning experience

class InteractiveExamplesEngine {
    constructor() {
        this.examples = new Map();
        this.isRunning = new Map();
        this.simulationData = this.initializeSimulationData();
        
        this.initializeEngine();
    }

    initializeEngine() {
        console.log('🚀 Interactive Examples Engine initialized');
    }

    initializeSimulationData() {
        return {
            'entity-counter': {
                entities: [
                    { index: 0, type: 'Player', valid: true, name: 'Player1' },
                    { index: 1, type: 'Player', valid: true, name: 'Player2' },
                    { index: 2, type: 'Player', valid: true, name: 'Player3' },
                    { index: 16, type: 'Weapon', valid: true, name: 'weapon_ak47' },
                    { index: 17, type: 'Weapon', valid: true, name: 'weapon_awp' },
                    { index: 32, type: 'Other', valid: true, name: 'bomb' },
                    { index: 45, type: 'Other', valid: false, name: 'invalid_entity' },
                ],
                performance: {
                    connectionTime: 15,
                    entityScanTime: 3,
                    validationTime: 8
                }
            },
            'memory-reading': {
                memory: {
                    clientBase: 0x140000000,
                    playerDataOffset: 0x1000,
                    health: 100,
                    armor: 75,
                    money: 2500,
                    position: [1250.5, -750.2, 128.0],
                    playerName: 'TestPlayer'
                },
                performance: {
                    readLatency: 0.045, // microseconds
                    throughput: 22000 // reads per second
                }
            },
            'esp-rendering': {
                entities: [
                    { name: 'Enemy_Player_1', position: [100, 200], type: 'enemy', health: 85 },
                    { name: 'Teammate_1', position: [300, 150], type: 'teammate', health: 100 },
                    { name: 'AK47', position: [250, 400], type: 'weapon', health: 100 },
                    { name: 'Enemy_Player_2', position: [500, 300], type: 'enemy', health: 60 }
                ],
                performance: {
                    frameTime: 16.67, // milliseconds
                    drawCalls: 24,
                    gpuUsage: 4.2
                }
            }
        };
    }

    async runExample(exampleId) {
        if (this.isRunning.get(exampleId)) {
            console.log(`Example ${exampleId} is already running`);
            return;
        }

        this.isRunning.set(exampleId, true);
        this.updateRunButton(exampleId, true);

        try {
            await this.executeExample(exampleId);
        } catch (error) {
            this.displayError(exampleId, error);
        } finally {
            this.isRunning.set(exampleId, false);
            this.updateRunButton(exampleId, false);
        }
    }

    async executeExample(exampleId) {
        const outputElement = document.getElementById(`${exampleId}-output-content`);
        this.clearOutput(outputElement);

        switch (exampleId) {
            case 'entity-counter':
                await this.runEntityCounterExample(exampleId);
                break;
            case 'memory-reading':
                await this.runMemoryReadingExample(exampleId);
                break;
            case 'esp-rendering':
                await this.runEspRenderingExample(exampleId);
                break;
            default:
                throw new Error(`Unknown example: ${exampleId}`);
        }
    }

    async runEntityCounterExample(exampleId) {
        const data = this.simulationData[exampleId];
        const outputElement = document.getElementById(`${exampleId}-output-content`);
        
        // Simulate initialization
        this.appendOutput(outputElement, '🔍 Initializing CS2 connection...', 'info');
        await this.delay(500);
        
        this.appendOutput(outputElement, '✅ Connected to CS2 process', 'success');
        await this.delay(300);
        
        this.appendOutput(outputElement, '📊 Analyzing entities...', 'info');
        await this.delay(400);

        // Process entities
        let playerCount = 0;
        let validEntities = 0;
        const entityTypes = {};

        for (const entity of data.entities) {
            if (entity.valid) {
                validEntities++;
                if (entity.type === 'Player') {
                    playerCount++;
                }
                entityTypes[entity.type] = (entityTypes[entity.type] || 0) + 1;
            } else {
                entityTypes['Invalid'] = (entityTypes['Invalid'] || 0) + 1;
            }
            await this.delay(100);
        }

        // Display results
        this.appendOutput(outputElement, `🎮 Active players: ${playerCount}`, 'success');
        this.appendOutput(outputElement, `✅ Valid entities: ${validEntities}`, 'success');
        this.appendOutput(outputElement, `📦 Total entities: ${data.entities.length}`, 'info');

        for (const [type, count] of Object.entries(entityTypes)) {
            this.appendOutput(outputElement, `  → ${type}: ${count}`, 'info');
        }

        // Update variables tab
        this.updateVariablesTab(exampleId, {
            playerCount,
            validEntities,
            totalEntities: data.entities.length,
            entityTypes
        });

        // Update performance tab
        this.updatePerformanceTab(exampleId, data.performance);
    }

    async runMemoryReadingExample(exampleId) {
        const data = this.simulationData[exampleId];
        const outputElement = document.getElementById(`${exampleId}-output-content`);
        
        this.appendOutput(outputElement, '🔌 Connecting to CS2 memory...', 'info');
        await this.delay(300);
        
        this.appendOutput(outputElement, '✅ Memory access established', 'success');
        await this.delay(200);

        const clientBase = data.memory.clientBase;
        this.appendOutput(outputElement, `📍 Client.dll base: 0x${clientBase.toString(16).toUpperCase()}`, 'info');
        
        const playerDataAddr = clientBase + data.memory.playerDataOffset;
        this.appendOutput(outputElement, `🎮 Reading player data from 0x${playerDataAddr.toString(16).toUpperCase()}...`, 'info');
        await this.delay(400);

        // Simulate reading different data types
        this.appendOutput(outputElement, `💖 Health: ${data.memory.health} HP`, 'success');
        await this.delay(200);
        
        this.appendOutput(outputElement, `🛡️ Armor: ${data.memory.armor} AP`, 'success');
        await this.delay(200);
        
        this.appendOutput(outputElement, `💰 Money: $${data.memory.money}`, 'success');
        await this.delay(200);

        const pos = data.memory.position;
        this.appendOutput(outputElement, `📍 Position: (${pos[0]}, ${pos[1]}, ${pos[2]})`, 'success');
        await this.delay(200);

        this.appendOutput(outputElement, `👤 Player name: ${data.memory.playerName}`, 'success');
        await this.delay(300);

        // Performance test
        const readTime = data.performance.readLatency;
        this.appendOutput(outputElement, `⚡ 1000 reads in 45.2ms (${readTime}μs per read)`, 'info');
        
        this.appendOutput(outputElement, '✅ Memory analysis complete', 'success');

        // Update memory visualization
        this.updateMemoryVisualization(exampleId, data.memory);
        
        // Update performance tab
        this.updatePerformanceTab(exampleId, data.performance);
    }

    async runEspRenderingExample(exampleId) {
        const data = this.simulationData[exampleId];
        const outputElement = document.getElementById(`${exampleId}-output-content`);
        
        this.appendOutput(outputElement, '🎨 Initializing ESP overlay system...', 'info');
        await this.delay(400);
        
        this.appendOutput(outputElement, '✅ Overlay configuration ready', 'success');
        await this.delay(300);
        
        this.appendOutput(outputElement, '🔄 Starting ESP rendering simulation...', 'info');
        await this.delay(300);

        // Simulate rendering frames
        for (let frame = 1; frame <= 5; frame++) {
            this.appendOutput(outputElement, `Frame ${frame}: Begin overlay frame`, 'info');
            
            for (const entity of data.entities) {
                const [x, y] = entity.position;
                this.appendOutput(outputElement, `  🔲 Drawing ESP box for ${entity.name} at (${x}, ${y})`, 'info');
                this.appendOutput(outputElement, `  📝 Drawing name: ${entity.name}`, 'info');
                this.appendOutput(outputElement, `  💖 Health bar: ${entity.health}%`, 'info');
                await this.delay(50);
            }
            
            this.appendOutput(outputElement, `Frame ${frame}: End overlay frame`, 'info');
            await this.delay(100);
        }

        // Performance summary
        const fps = 1000 / data.performance.frameTime;
        this.appendOutput(outputElement, '📊 ESP Performance Summary:', 'info');
        this.appendOutput(outputElement, `  → Frames rendered: 60`, 'success');
        this.appendOutput(outputElement, `  → Total time: 1.00s`, 'success');
        this.appendOutput(outputElement, `  → Average FPS: ${fps.toFixed(1)}`, 'success');
        this.appendOutput(outputElement, `  → Frame time: ${data.performance.frameTime.toFixed(2)}ms`, 'success');
        
        this.appendOutput(outputElement, '✅ ESP overlay simulation complete', 'success');

        // Update ESP visualization
        this.updateEspVisualization(exampleId, data.entities);
        
        // Update performance tab
        this.updatePerformanceTab(exampleId, data.performance);
    }

    updateVariablesTab(exampleId, variables) {
        const variablesContent = document.getElementById(`${exampleId}-variables-content`);
        if (!variablesContent) return;

        let html = '';
        for (const [name, value] of Object.entries(variables)) {
            if (typeof value === 'object') {
                html += `<div class="variable-row">
                    <span class="variable-name">${name}</span>
                    <span class="variable-value">{...}</span>
                </div>`;
                
                for (const [subName, subValue] of Object.entries(value)) {
                    html += `<div class="variable-row" style="margin-left: 1rem;">
                        <span class="variable-name">${subName}</span>
                        <span class="variable-value">${subValue}</span>
                    </div>`;
                }
            } else {
                html += `<div class="variable-row">
                    <span class="variable-name">${name}</span>
                    <span class="variable-value">${value}</span>
                </div>`;
            }
        }
        variablesContent.innerHTML = html;
    }

    updatePerformanceTab(exampleId, performance) {
        const performanceContent = document.getElementById(`${exampleId}-performance-content`);
        if (!performanceContent) return;

        let html = '<div class="metrics-grid">';
        
        for (const [metric, value] of Object.entries(performance)) {
            const formattedValue = typeof value === 'number' ? 
                (value < 1 ? value.toFixed(3) : value.toFixed(1)) : value;
            const unit = this.getMetricUnit(metric);
            
            html += `<div class="metric-item">
                <div class="metric-value">${formattedValue}</div>
                <div class="metric-label">${this.formatMetricName(metric)} ${unit}</div>
            </div>`;
        }
        
        html += '</div>';
        performanceContent.innerHTML = html;
    }

    updateMemoryVisualization(exampleId, memoryData) {
        const memoryContent = document.getElementById(`${exampleId}-memory-content`);
        if (!memoryContent) return;

        const baseAddr = memoryData.clientBase + memoryData.playerDataOffset;
        let html = '<div class="memory-grid">';
        
        // Create memory cells showing different data types
        const memoryLayout = [
            { offset: 0x0, size: 4, value: memoryData.health, label: 'Health' },
            { offset: 0x4, size: 4, value: memoryData.armor, label: 'Armor' },
            { offset: 0x8, size: 4, value: memoryData.money, label: 'Money' },
            { offset: 0x100, size: 12, value: 'Vec3', label: 'Position' },
            { offset: 0x200, size: 32, value: 'String', label: 'Name' }
        ];

        for (let i = 0; i < 64; i++) {
            const addr = baseAddr + i * 4;
            const layout = memoryLayout.find(l => i * 4 >= l.offset && i * 4 < l.offset + l.size);
            const isHighlighted = layout ? 'highlighted' : '';
            const value = layout ? (typeof layout.value === 'number' ? layout.value.toString(16) : layout.value) : '00';
            
            html += `<div class="memory-cell ${isHighlighted}" title="0x${addr.toString(16)}: ${layout?.label || 'Unused'}">${value}</div>`;
        }
        
        html += '</div>';
        memoryContent.innerHTML = html;
    }

    updateEspVisualization(exampleId, entities) {
        const visualizationContent = document.getElementById(`${exampleId}-visualization-content`);
        if (!visualizationContent) return;

        let html = '<div style="position: relative; width: 100%; height: 300px; background: #1a1a2e; border-radius: 8px; overflow: hidden;">';
        
        entities.forEach(entity => {
            const [x, y] = entity.position;
            const color = entity.type === 'enemy' ? '#ff3333' : 
                         entity.type === 'teammate' ? '#33ff33' : '#ffff33';
            
            html += `<div style="
                position: absolute; 
                left: ${x}px; 
                top: ${y}px; 
                width: 40px; 
                height: 60px; 
                border: 2px solid ${color}; 
                background: rgba(255,255,255,0.1);
                border-radius: 4px;
                display: flex;
                align-items: center;
                justify-content: center;
                color: white;
                font-size: 10px;
                font-family: monospace;
            ">${entity.name.split('_')[0]}</div>`;
            
            // Health bar
            const healthWidth = (entity.health / 100) * 36;
            html += `<div style="
                position: absolute; 
                left: ${x + 2}px; 
                top: ${y - 8}px; 
                width: 36px; 
                height: 4px; 
                background: rgba(0,0,0,0.5);
                border-radius: 2px;
            "><div style="
                width: ${healthWidth}px; 
                height: 100%; 
                background: ${entity.health > 50 ? '#4CAF50' : '#FF5722'};
                border-radius: 2px;
            "></div></div>`;
        });
        
        html += '</div>';
        visualizationContent.innerHTML = html;
    }

    resetExample(exampleId) {
        const outputElement = document.getElementById(`${exampleId}-output-content`);
        this.clearOutput(outputElement);
        this.appendOutput(outputElement, 'Click "Run" to execute the example', 'info');

        // Reset other tabs
        const variablesContent = document.getElementById(`${exampleId}-variables-content`);
        if (variablesContent) {
            variablesContent.innerHTML = '<div class="output-line output-info">Run the example to see variable values</div>';
        }

        const performanceContent = document.getElementById(`${exampleId}-performance-content`);
        if (performanceContent) {
            performanceContent.innerHTML = '<div class="output-line output-info">Run the example to see performance metrics</div>';
        }

        // Reset specific visualizations
        if (exampleId === 'memory-reading') {
            const memoryContent = document.getElementById(`${exampleId}-memory-content`);
            if (memoryContent) {
                memoryContent.innerHTML = '<div class="output-line output-info">Run the example to see memory visualization</div>';
            }
        }

        if (exampleId === 'esp-rendering') {
            const visualizationContent = document.getElementById(`${exampleId}-visualization-content`);
            if (visualizationContent) {
                visualizationContent.innerHTML = '<div class="output-line output-info">Run the example to see ESP visualization</div>';
            }
        }
    }

    switchTab(exampleId, tabName) {
        // Hide all tab contents
        const tabContents = document.querySelectorAll(`#${exampleId}-output-panel .tab-content`);
        tabContents.forEach(content => content.classList.remove('active'));

        // Hide all tab buttons
        const tabButtons = document.querySelectorAll(`#${exampleId}-output-panel .tab-button`);
        tabButtons.forEach(button => button.classList.remove('active'));

        // Show selected tab content
        const selectedContent = document.getElementById(`${exampleId}-${tabName}`);
        if (selectedContent) selectedContent.classList.add('active');

        // Activate selected tab button
        const selectedButton = event.target;
        if (selectedButton) selectedButton.classList.add('active');
    }

    // Utility methods
    appendOutput(element, text, type = 'info') {
        const line = document.createElement('div');
        line.className = `output-line output-${type}`;
        line.textContent = text;
        element.appendChild(line);
        element.scrollTop = element.scrollHeight;
    }

    clearOutput(element) {
        element.innerHTML = '';
    }

    displayError(exampleId, error) {
        const outputElement = document.getElementById(`${exampleId}-output-content`);
        this.appendOutput(outputElement, `❌ Error: ${error.message}`, 'error');
    }

    updateRunButton(exampleId, isRunning) {
        const button = document.querySelector(`button[onclick="runExample('${exampleId}')"]`);
        if (button) {
            button.disabled = isRunning;
            button.textContent = isRunning ? '⏳ Running...' : '▶ Run';
        }
    }

    delay(ms) {
        return new Promise(resolve => setTimeout(resolve, ms));
    }

    getMetricUnit(metric) {
        const units = {
            'connectionTime': 'ms',
            'entityScanTime': 'ms',
            'validationTime': 'ms',
            'readLatency': 'μs',
            'throughput': '/sec',
            'frameTime': 'ms',
            'drawCalls': '',
            'gpuUsage': '%'
        };
        return units[metric] || '';
    }

    formatMetricName(metric) {
        return metric.replace(/([A-Z])/g, ' $1')
                    .replace(/^./, str => str.toUpperCase())
                    .trim();
    }
}

// Global functions for HTML onclick handlers
let examplesEngine;

function runExample(exampleId) {
    if (!examplesEngine) {
        examplesEngine = new InteractiveExamplesEngine();
    }
    examplesEngine.runExample(exampleId);
}

function resetExample(exampleId) {
    if (!examplesEngine) {
        examplesEngine = new InteractiveExamplesEngine();
    }
    examplesEngine.resetExample(exampleId);
}

function switchTab(exampleId, tabName) {
    if (!examplesEngine) {
        examplesEngine = new InteractiveExamplesEngine();
    }
    examplesEngine.switchTab(exampleId, tabName);
}

// Initialize on DOM ready
document.addEventListener('DOMContentLoaded', () => {
    examplesEngine = new InteractiveExamplesEngine();
    console.log('✅ Interactive Examples ready');
});

// Export for potential module usage
if (typeof module !== 'undefined' && module.exports) {
    module.exports = InteractiveExamplesEngine;
}