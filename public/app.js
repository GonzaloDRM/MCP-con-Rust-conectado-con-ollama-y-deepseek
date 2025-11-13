const MCP_SERVER = 'http://localhost:3000';
let currentMode = 'normal'; // 'normal' o 'auto'

async function sendMessage() {
    const input = document.getElementById('messageInput');
    const message = input.value.trim();

    if (!message) return;

    // Agregar mensaje del usuario
    addMessage('user', message);
    input.value = '';

    // Determinar el método basado en el modo actual
    let method, params;

    if (message.startsWith('/')) {
        // Comando especial (siempre funciona igual)
        const parts = message.slice(1).split(' ');
        switch(parts[0]) {
            case 'list':
                method = 'filesystem/listDirectory';
                params = { path: parts[1] || '.' };
                break;
            case 'mkdir':
                method = 'filesystem/createDirectory';
                params = { path: parts[1] || 'nueva_carpeta' };
                break;
            case 'write':
                method = 'filesystem/writeFile';
                params = {
                    path: parts[1] || 'archivo.txt',
                    content: parts.slice(2).join(' ') || 'Contenido por defecto'
                };
                break;
            case 'models':
                method = 'ollama/listModels';
                params = {};
                break;
            case 'ask':
                method = 'ollama/chat';
                params = { prompt: parts.slice(1).join(' ') };
                break;
            case 'auto':
                switchToAutoMode();
                return;
            case 'normal':
                switchToNormalMode();
                return;
            default:
                method = currentMode === 'auto' ? 'ollama/chat_auto' : 'ollama/chat';
                params = { prompt: message };
        }
    } else {
        // Chat normal - depende del modo
        method = currentMode === 'auto' ? 'ollama/chat_auto' : 'ollama/chat';
        params = { prompt: message };
    }

    try {
        const response = await fetch(`${MCP_SERVER}/mcp`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({
                method: method,
                params: params
            })
        });

        const data = await response.json();

        if (data.success) {
            addMessage('assistant', data.message);
        } else {
            addMessage('assistant', `❌ Error: ${data.message}`);
        }
    } catch (error) {
        addMessage('assistant', `❌ Error de conexión: ${error.message}`);
    }
}

function switchToAutoMode() {
    currentMode = 'auto';
    addMessage('system', '🔧 <strong>Modo Automático Activado</strong><br>Ahora Ollama puede ejecutar acciones automáticamente. Decile cosas como:<br>"creá una carpeta llamada proyectos"<br>"listá el contenido del directorio actual"<br>"creá un archivo llamado notas.txt con algún contenido"');
    updateModeIndicator();
}

function switchToNormalMode() {
    currentMode = 'normal';
    addMessage('system', '💬 <strong>Modo Normal Activado</strong><br>Ollama solo responde con texto. Usá comandos manuales con /');
    updateModeIndicator();
}

function updateModeIndicator() {
    const indicator = document.getElementById('modeIndicator');
    if (indicator) {
        indicator.textContent = currentMode === 'auto' ? '🤖 Automático' : '💬 Normal';
        indicator.className = `mode-indicator ${currentMode}`;
    }
}

function quickAction(method, params) {
    fetch(`${MCP_SERVER}/mcp`, {
        method: 'POST',
        headers: {
            'Content-Type': 'application/json',
        },
        body: JSON.stringify({
            method: method,
            params: params
        })
    })
        .then(response => response.json())
        .then(data => {
            if (data.success) {
                addMessage('assistant', data.message);
            } else {
                addMessage('assistant', `❌ Error: ${data.message}`);
            }
        })
        .catch(error => {
            addMessage('assistant', `❌ Error: ${error.message}`);
        });
}

function addMessage(sender, content) {
    const messages = document.getElementById('messages');
    const messageDiv = document.createElement('div');

    if (sender === 'system') {
        messageDiv.className = 'message system';
        messageDiv.innerHTML = `
            <div class="avatar">⚙️</div>
            <div class="content">
                <p>${content}</p>
            </div>
        `;
    } else {
        messageDiv.className = `message ${sender}`;
        messageDiv.innerHTML = `
            <div class="avatar">${sender === 'user' ? '👤' : '🦙'}</div>
            <div class="content">
                <p>${content}</p>
            </div>
        `;
    }

    messages.appendChild(messageDiv);
    scrollToBottom();
}

function handleKeyPress(event) {
    if (event.key === 'Enter') {
        sendMessage();
    }
}

function scrollToBottom() {
    const container = document.getElementById('chatContainer');
    container.scrollTop = container.scrollHeight;
}

// Inicialización
document.addEventListener('DOMContentLoaded', function() {
    // Agregar indicador de modo al header
    const header = document.querySelector('.header');
    header.innerHTML += '<div id="modeIndicator" class="mode-indicator normal">💬 Normal</div>';

    // Mensaje de bienvenida
    addMessage('assistant', '💡 <strong>Bienvenido al MCP Assistant!</strong><br>' +
        '<strong>Modos disponibles:</strong><br>' +
        '- <strong>Normal:</strong> Ollama solo responde texto<br>' +
        '- <strong>Automático:</strong> Ollama ejecuta acciones<br><br>' +
        '<strong>Comandos:</strong><br>' +
        '/auto - Activar modo automático<br>' +
        '/normal - Volver a modo normal<br>' +
        '/mkdir [nombre] - Crear carpeta<br>' +
        '/list [ruta] - Listar directorio<br>' +
        '/write [archivo] [contenido] - Crear archivo<br>' +
        '/models - Listar modelos Ollama');
});