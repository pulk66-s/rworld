# Frame Service

The Frame Service manages frames that can be applied to cards. A frame is a decorative element (image or small video like GIF) that can be placed around cards to customize their appearance.

## Architecture

The frame system consists of three services:

### 1. frame_svc
Manages frame definitions (templates). Each frame has:
- `id`: Unique identifier
- `name`: Frame name
- `media_url`: URL to the frame media (image/GIF)

### 2. frame_instance_svc
Manages frame instances owned by users. Each frame instance has:
- `id`: Unique identifier
- `frame`: Reference to the frame definition
- `owner`: User who owns this frame instance

### 3. frame_instance_inventory_svc
Manages the storage of frame instances in user inventories with quantities.
Provides HTTP endpoints for:
- Adding frames to inventory
- Removing frames from inventory
- Checking frame quantity
- Listing all frames in an inventory

## Database Schema

The database schema includes three tables:
- `frames`: Frame definitions
- `frame_instances`: Individual frame instances owned by users
- `frame_inventories`: Frame quantities in user inventories

See `db/frames_schema.sql` for the complete schema.

## Usage

### Creating a frame
Creates a new frame definition that can be instantiated for users.

### Frame Instances
Each user can have multiple instances of the same frame, tracked via the inventory system.

### HTTP API (from frame_instance_inventory_svc)

#### Add frame to inventory
```
POST /inventories/{inventory_id}/frames/{frame_id}/add
Body: { "quantity": 1 }
```

#### Remove frame from inventory
```
POST /inventories/{inventory_id}/frames/{frame_id}/remove
Body: { "quantity": 1 }
```

#### Get frame quantity
```
GET /inventories/{inventory_id}/frames/{frame_id}
```

#### List all frames in inventory
```
GET /inventories/{inventory_id}/frames
```

## Example Response

```json
{
  "status": "Success",
  "quantity": 5
}
```

or for listing:

```json
{
  "status": "Success",
  "frames": [
    { "frame_id": 1, "quantity": 3 },
    { "frame_id": 2, "quantity": 1 }
  ]
}
```
