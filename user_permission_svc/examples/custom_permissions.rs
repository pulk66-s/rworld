// Example of how to create custom permissions for your own crate

use user_permission_svc::{
    Permission, PermissionAction, PermissionTarget,
};

// Define custom actions for a file management system
#[derive(Debug, Clone)]
pub enum FileAction {
    Upload,
    Download,
    Share,
    Delete,
    Rename,
}

impl PermissionAction for FileAction {
    fn as_str(&self) -> &str {
        match self {
            FileAction::Upload => "upload",
            FileAction::Download => "download",
            FileAction::Share => "share",
            FileAction::Delete => "delete",
            FileAction::Rename => "rename",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "upload" => Ok(FileAction::Upload),
            "download" => Ok(FileAction::Download),
            "share" => Ok(FileAction::Share),
            "delete" => Ok(FileAction::Delete),
            "rename" => Ok(FileAction::Rename),
            other => Err(format!("Invalid file action: {}", other)),
        }
    }
}

// Define custom targets for different file types
#[derive(Debug, Clone)]
pub enum FileType {
    Document,
    Image,
    Video,
    Audio,
    Archive,
}

impl PermissionTarget for FileType {
    fn as_str(&self) -> &str {
        match self {
            FileType::Document => "document",
            FileType::Image => "image",
            FileType::Video => "video",
            FileType::Audio => "audio",
            FileType::Archive => "archive",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "document" => Ok(FileType::Document),
            "image" => Ok(FileType::Image),
            "video" => Ok(FileType::Video),
            "audio" => Ok(FileType::Audio),
            "archive" => Ok(FileType::Archive),
            other => Err(format!("Invalid file type: {}", other)),
        }
    }
}

// Create a type alias for your custom permission type
pub type FilePermission = Permission<FileType, FileAction>;

fn main() {
    println!("This example demonstrates how to define custom permission types.");
    println!("See the code and comments for details on how to use them.");
}

// Example usage:
// 
// use user_permission_svc::{{PermissionStorage, UserPermissionService, PermissionServiceTrait}};
// use common::SQLConnector;
// use user::User;
//
// async fn example(db_connector: SQLConnector, user: User) -> Result<(), String> {
//     // Create storage with your custom types
//     let storage = PermissionStorage::<FileType, FileAction>::new(db_connector);
//     let service = UserPermissionService::new(storage);
//
//     // Create a permission: user can upload documents
//     let permission = FilePermission::new(
//         user.clone(),
//         FileType::Document,
//         FileAction::Upload,
//     );
//     service.create_permission(permission).await?;
//
//     // Create multiple permissions at once
//     let permissions = vec![
//         FilePermission::new(user.clone(), FileType::Image, FileAction::Upload),
//         FilePermission::new(user.clone(), FileType::Image, FileAction::Download),
//         FilePermission::new(user.clone(), FileType::Video, FileAction::Download),
//     ];
//     service.create_many_permissions(permissions).await?;
//
//     // Check user permissions
//     if let Some(perm) = service.get_by_user_id(user.id as u32).await? {
//         println!("User {} can {} {}", 
//             perm.user().name,
//             perm.action().as_str(),
//             perm.target().as_str()
//         );
//     }
//
//     Ok(())
// }
