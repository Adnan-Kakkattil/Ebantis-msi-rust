# Dashboard Integration Guide

This guide shows how to integrate the Ebantis MSI installer with your dashboard's "Download Agent" functionality.

## Overview

When a user clicks "Download Agent" in the dashboard, the system should:
1. Get the branch_id for that user/branch
2. Generate/download an MSI file with the branch_id in the filename
3. Provide the MSI to the user for installation

## Implementation Options

### Option 1: Pre-generated MSIs (Recommended)

Generate MSI files for each branch ahead of time and store them on the server.

**Advantages:**
- Fast downloads (no generation time)
- Can be cached/CDN'd
- Simple implementation

**Implementation:**

```javascript
// Frontend: Download button
function downloadAgent(branchId) {
    const msiUrl = `/api/downloads/EbantisTrack_${branchId}.msi`;
    window.location.href = msiUrl;
}

// Backend: Serve pre-generated MSI
app.get('/api/downloads/:filename', (req, res) => {
    const filename = req.params.filename;
    const filePath = path.join(MSI_STORAGE_DIR, filename);
    
    if (fs.existsSync(filePath)) {
        res.download(filePath);
    } else {
        res.status(404).send('MSI not found');
    }
});
```

**MSI Generation Script:**

```powershell
# generate-msis.ps1
# Generate MSI for each branch

$branches = Get-BranchesFromDatabase  # Your function to get all branches

foreach ($branch in $branches) {
    $branchId = $branch.Id
    $msiName = "EbantisTrack_$branchId.msi"
    
    # Build MSI with branch_id in filename
    cd "Ebantis msi rust"
    cargo build --release
    
    cd wix
    candle.exe -out main.wixobj main.wxs
    light.exe -out "..\..\msi-storage\$msiName" main.wixobj
    
    Write-Host "Generated: $msiName"
}
```

### Option 2: Dynamic MSI Generation

Generate MSI on-demand when user requests download.

**Advantages:**
- No storage needed
- Always up-to-date
- Can customize per request

**Disadvantages:**
- Slower (generation time)
- More server resources

**Implementation:**

```javascript
// Frontend: Same as Option 1
function downloadAgent(branchId) {
    const msiUrl = `/api/downloads/generate?branchId=${branchId}`;
    window.location.href = msiUrl;
}

// Backend: Generate MSI on-demand
app.get('/api/downloads/generate', async (req, res) => {
    const branchId = req.query.branchId;
    
    // Validate branch_id exists
    if (!await validateBranchId(branchId)) {
        return res.status(400).send('Invalid branch ID');
    }
    
    // Generate MSI
    const msiPath = await generateMSI(branchId);
    
    // Stream to client
    res.download(msiPath, `EbantisTrack_${branchId}.msi`, (err) => {
        // Cleanup temp file
        if (msiPath.startsWith('/tmp/')) {
            fs.unlinkSync(msiPath);
        }
    });
});

async function generateMSI(branchId) {
    const tempDir = '/tmp/msi-generation';
    fs.mkdirSync(tempDir, { recursive: true });
    
    // Build Rust project
    execSync('cargo build --release', { cwd: 'Ebantis msi rust' });
    
    // Compile WiX
    execSync('candle.exe -out main.wixobj main.wxs', { 
        cwd: 'Ebantis msi rust/wix' 
    });
    
    // Link MSI with branch_id in filename
    const msiPath = path.join(tempDir, `EbantisTrack_${branchId}.msi`);
    execSync(`light.exe -out "${msiPath}" main.wixobj`, {
        cwd: 'Ebantis msi rust/wix'
    });
    
    return msiPath;
}
```

### Option 3: Template-Based Generation

Use a template MSI and inject branch_id during download.

**Implementation:**

```javascript
// Use a generic MSI template
// Inject branch_id via custom action or registry

app.get('/api/downloads/:branchId', (req, res) => {
    const branchId = req.params.branchId;
    
    // Read template MSI
    const templateMsi = fs.readFileSync('template.msi');
    
    // Modify MSI to include branch_id
    // (This requires MSI manipulation library)
    const customMsi = injectBranchId(templateMsi, branchId);
    
    res.setHeader('Content-Disposition', 
        `attachment; filename="EbantisTrack_${branchId}.msi"`);
    res.send(customMsi);
});
```

## Recommended Approach

**Use Option 1 (Pre-generated MSIs)** for production:

1. **Build Process:**
   ```powershell
   # Automated build on CI/CD
   .\build.ps1
   # Rename MSI with branch_id
   Rename-Item "EbantisTrack_*.msi" "EbantisTrack_${BRANCH_ID}.msi"
   # Upload to storage/CDN
   ```

2. **Storage:**
   - Store MSIs in cloud storage (S3, Azure Blob, etc.)
   - Use CDN for fast downloads
   - Version control (keep old versions for rollback)

3. **Dashboard Integration:**
   ```javascript
   // React/Vue component example
   function DownloadAgentButton({ branchId }) {
       const handleDownload = () => {
           const msiUrl = `https://cdn.ebantis.com/downloads/EbantisTrack_${branchId}.msi`;
           window.open(msiUrl, '_blank');
       };
       
       return (
           <button onClick={handleDownload}>
               Download Agent
           </button>
       );
   }
   ```

## Security Considerations

1. **Validate Branch ID:**
   - Verify branch_id exists in database
   - Check user has permission for that branch
   - Prevent path traversal attacks

2. **MSI Signing:**
   - Sign MSI with code signing certificate
   - Prevents "Unknown Publisher" warnings
   - Increases trust

3. **Access Control:**
   - Require authentication to download
   - Log download events
   - Rate limit downloads

## Example: Complete Integration

```javascript
// Backend API (Node.js/Express)
const express = require('express');
const path = require('path');
const fs = require('fs');

const app = express();

// Download endpoint
app.get('/api/agent/download/:branchId', authenticateUser, async (req, res) => {
    const { branchId } = req.params;
    const userId = req.user.id;
    
    // 1. Verify user has access to this branch
    const hasAccess = await checkBranchAccess(userId, branchId);
    if (!hasAccess) {
        return res.status(403).json({ error: 'Access denied' });
    }
    
    // 2. Validate branch_id format (UUID)
    const uuidRegex = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
    if (!uuidRegex.test(branchId)) {
        return res.status(400).json({ error: 'Invalid branch ID format' });
    }
    
    // 3. Get MSI file path
    const msiFilename = `EbantisTrack_${branchId}.msi`;
    const msiPath = path.join(MSI_STORAGE_DIR, msiFilename);
    
    // 4. Check if MSI exists
    if (!fs.existsSync(msiPath)) {
        return res.status(404).json({ error: 'MSI not found. Please contact support.' });
    }
    
    // 5. Log download event
    await logDownloadEvent(userId, branchId, msiFilename);
    
    // 6. Send MSI file
    res.setHeader('Content-Type', 'application/octet-stream');
    res.setHeader('Content-Disposition', `attachment; filename="${msiFilename}"`);
    res.sendFile(msiPath);
});

// Frontend (React)
function AgentDownloadButton({ branchId }) {
    const [downloading, setDownloading] = useState(false);
    
    const handleDownload = async () => {
        setDownloading(true);
        
        try {
            const response = await fetch(`/api/agent/download/${branchId}`, {
                method: 'GET',
                credentials: 'include', // Include auth cookies
            });
            
            if (!response.ok) {
                throw new Error('Download failed');
            }
            
            // Trigger browser download
            const blob = await response.blob();
            const url = window.URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `EbantisTrack_${branchId}.msi`;
            document.body.appendChild(a);
            a.click();
            window.URL.revokeObjectURL(url);
            document.body.removeChild(a);
            
        } catch (error) {
            alert('Failed to download agent. Please try again.');
        } finally {
            setDownloading(false);
        }
    };
    
    return (
        <button 
            onClick={handleDownload} 
            disabled={downloading}
            className="download-button"
        >
            {downloading ? 'Downloading...' : 'Download Agent'}
        </button>
    );
}
```

## Testing

1. **Test MSI Generation:**
   ```powershell
   # Generate test MSI
   $testBranchId = "00000000-0000-0000-0000-000000000000"
   .\build.ps1
   # Rename to include branch_id
   ```

2. **Test Download:**
   - Upload test MSI to server
   - Click download button in dashboard
   - Verify filename contains branch_id
   - Install MSI and verify branch_id is extracted

3. **Test Installation:**
   - Run MSI as administrator
   - Check logs for branch_id extraction
   - Verify API calls use correct branch_id

## Monitoring

Track these metrics:
- Download count per branch
- Installation success rate
- Branch ID extraction failures
- MSI generation errors

## Support

If users report issues:
1. Check MSI filename format
2. Verify branch_id is valid UUID
3. Check installation logs
4. Verify API connectivity

