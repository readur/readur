# User Management Guide

This comprehensive guide covers user administration, authentication, role-based access control, and user preferences in Readur.

## Table of Contents

- [Overview](#overview)
- [Authentication Methods](#authentication-methods)
- [User Roles and Permissions](#user-roles-and-permissions)
- [Admin User Management](#admin-user-management)
- [User Settings and Preferences](#user-settings-and-preferences)
- [OIDC/SSO Integration](#oidcsso-integration)
- [Security Best Practices](#security-best-practices)
- [Troubleshooting](#troubleshooting)

## Overview

Readur provides a comprehensive user management system with support for both local authentication and enterprise SSO integration. The system features:

- **Dual Authentication**: Local accounts and OIDC/SSO support
- **Role-Based Access Control**: Admin and User roles with distinct permissions
- **User Preferences**: Extensive per-user configuration options
- **Enterprise Integration**: OIDC support for corporate identity providers
- **Security Features**: JWT tokens, bcrypt password hashing, and session management

## Authentication Methods

### Local Authentication

Local authentication uses traditional username/password combinations stored securely in Readur's database.

#### Features:

Local authentication provides robust security through multiple layers of protection. **Secure Storage** ensures passwords are never stored in plain text, using bcrypt hashing with a cost factor of 12 to resist brute force attacks even if the database is compromised.

Authentication sessions are managed through **JWT Tokens** whose lifetime is set by `JWT_TTL_HOURS` (default 12 hours). Signing out (`POST /api/auth/logout`) revokes all of the user's sessions, and users can change their own password with `POST /api/auth/password`. The system supports **User Registration** for self-service account creation when `ALLOW_REGISTRATION=true` (default `false`); self-registered accounts require administrator approval before they can sign in.

**Password Rules**: local passwords must be at least 8 characters and at most 72 bytes (the bcrypt limit). Failed sign-ins are rate-limited per username and address rather than locking the account. There is no configurable password policy, password history or email-based password recovery; an administrator resets a forgotten password from Settings → Users.

#### Creating Local Users:

1. **Admin Creation** (via Settings):
   Administrators can create new user accounts directly through the settings interface. Navigate to Settings → Users (admin access required), then click "Add User" to open the creation form. Enter the new user's username, email address, and initial password, then assign the appropriate role (Admin or User). The system will validate the information and create the account immediately.

2. **Self Registration** (if enabled with `ALLOW_REGISTRATION=true`; disabled by default):
   New users can create their own accounts by visiting the registration page. They'll need to provide a username, email address, and secure password. Accounts created through self-registration are assigned the User role and are created **disabled**. An administrator approves an account by marking it active in Settings → Users (or `PUT /api/users/{id}` with `{"is_active": true}`); until then the user cannot sign in. The role is chosen when an account is created; existing accounts cannot be promoted or demoted through the interface or API.

### OIDC/SSO Authentication

OIDC (OpenID Connect) authentication integrates with enterprise identity providers for single sign-on.

#### Supported Features:

The OIDC implementation follows industry standards for maximum compatibility. **Standard OIDC Flow** uses the authorization code flow with PKCE (Proof Key for Code Exchange) for enhanced security, protecting against authorization code interception attacks.

**Automatic Discovery** simplifies configuration by reading provider settings from the standard `.well-known/openid-configuration` endpoint, eliminating manual configuration of authorization, token, and userinfo endpoints. The system handles **User Provisioning** seamlessly, automatically creating user accounts on first login with information from the identity provider.

**Identity Linking** ensures users are consistently identified by mapping OIDC identities to local user accounts using the subject claim and issuer URL. The system does not map OIDC groups or custom claims to roles: every new OIDC account gets the `user` role, and roles are not changed by the identity provider.

#### Supported Providers:

Readur integrates with leading identity providers to support diverse organizational needs. **Microsoft Azure AD** provides comprehensive enterprise identity management with seamless integration into Microsoft 365 environments, supporting both cloud and hybrid deployments.

**Google Workspace** offers enterprise SSO for organizations using Google's productivity suite, with automatic user provisioning and group synchronization capabilities. **Okta** delivers a popular enterprise identity platform with extensive application integrations and advanced security features.

For flexible deployment options, **Auth0** provides a developer-friendly authentication platform with extensive customization options and multi-tenant support. **Keycloak** offers a powerful open-source identity management solution perfect for self-hosted environments. Additionally, **Generic OIDC** support ensures compatibility with any standards-compliant provider, including PingIdentity, OneLogin, and custom implementations.

See the [OIDC Setup Guide](oidc-setup.md) for detailed configuration instructions.

## User Roles and Permissions

### User Role

**Standard Users** have access to core document management functionality:

**Permissions:**
- ✅ Upload and manage own documents
- ✅ Search all documents (based on sharing settings)
- ✅ Configure personal settings and preferences
- ✅ Create and manage personal labels
- ✅ Use OCR processing features
- ✅ Access personal sources (WebDAV, S3; local folders only within `LOCAL_SOURCE_ALLOWED_PATHS` when that is set)
- ✅ View personal notifications
- ❌ User management (cannot create/modify other users)
- ❌ System-wide settings or configuration
- ❌ Access to other users' private documents

### Admin Role

**Administrators** have full system access and user management capabilities:

**Additional Permissions:**
- ✅ **User Management**: Create, modify, and delete user accounts
- ✅ **System Settings**: Configure global system parameters
- ✅ **User Impersonation**: Access other users' documents (if needed)
- ✅ **System Monitoring**: View system health and performance metrics
- ✅ **Advanced Configuration**: OCR settings, source configurations
- ✅ **Security Management**: Token management, authentication settings

**Default Admin Account:**
- Username: from `ADMIN_USERNAME` (default `admin`); email from `ADMIN_EMAIL` (default `<username>@localhost`)
- Password: `ADMIN_PASSWORD` if set; otherwise generated on first startup and written to `initial-admin-password` in the `.readur` directory inside `UPLOAD_PATH` (`/app/uploads/.readur/initial-admin-password` in Docker, mode `0600`, location configurable with `ADMIN_PASSWORD_FILE`). It is not written to the logs.

## Groups and Shared Labels

Documents are private to their owner unless they carry a **shared label** (a category). Only administrators create shared labels and manage who may use them.

- **Groups** are named sets of accounts, managed in Settings → Groups by an administrator. Adding or removing an account from a group changes what that account can see at once.
- A shared label **grants a role to a group**:
  - `viewer`: members see the label and every document that carries it. They can read, download, search and comment on those documents, and nothing else.
  - `contributor`: members may also put the label on their own documents, which shares those documents with the other members of the granted groups, and edit all custom metadata of documents shared through their labels.
- Putting a shared label on a document is what shares it. Removing the label takes the document out of the groups' view again, unless another shared label keeps it visible. Deleting a shared label, a group or a grant revokes access the same way.
- A document's owner keeps every right over it: editing, re-running OCR, public share links and deletion stay with the owner (and administrators); custom metadata can also be edited by a contributor of a shared label on the document. A viewer of a shared document cannot change or delete it.
- Personal labels are unchanged: they belong to one user and nobody else sees them.
- Members of a granted group see their shared labels and metadata fields read-only in Settings → Labels and Settings → Document metadata; only administrators manage shared labels, grants and their metadata fields.
- Metadata fields scoped to a shared label are defined by administrators in Settings → Document metadata and apply to every document carrying the label. Document owners fill in their values on their own documents; contributors can also edit the metadata of documents shared through their shared labels; viewers read it.

Administrators manage shared labels and their grants in Settings → Labels, together with their personal labels. The REST API is described in the [API reference](api-reference.md#labels) and [Groups](api-reference.md#groups).

## Admin User Management

### Accessing User Management

1. Log in as an administrator
2. Navigate to **Settings** → **Users**
3. The user management interface displays all system users

### User Management Operations

#### Creating Users

1. **Click "Add User"** in the Users section
2. **Fill out user information**:
   ```
   Username: john.doe
   Email: john.doe@company.com
   Password: [secure-password]
   Role: User (or Admin)
   ```
3. **Save** to create the account
4. **Notify the user** of their credentials

#### Modifying Users

**Edit** on a user row opens the dialog to change its username or email address, or to set a new password. The switch in the same row activates or deactivates the account: a deactivated account cannot sign in by any method. Changing the password or deactivating an account signs that user out of every existing session.

Role changes and filters on the user list are not supported.

#### Deleting Users

1. **Select the user** to delete
2. **Click "Delete"** 
3. **Confirm deletion** (this action cannot be undone)

**Important Notes:**
- Users cannot delete their own accounts
- Deleting a user removes all their documents and settings
- Consider disabling instead of deleting for user retention

#### Bulk Operations

**Future Feature**: Bulk user operations for enterprise deployments:
- Bulk user import from CSV
- Bulk role changes
- Bulk user deactivation

### User Information Display

The user management interface shows:
- **Username and Email**: Primary identification
- **Created Date**: Account creation timestamp
- **Status**: Active or disabled, with the switch that changes it and an Admin tag for administrators
- **Watch Directory**: When per-user watch directories are enabled

## User Settings and Preferences

### Personal Settings Access

Users can configure their preferences via:
1. **User Menu** → **Settings** (top-right corner)
2. **Settings Page** → **Personal** tab

### Settings Categories

#### OCR Preferences

**Language Settings:**
- **OCR Language**: Primary language for text recognition (25+ languages)
- **Fallback Languages**: Secondary languages for mixed documents
- **Auto-Detection**: Automatic language detection (if supported)

**Processing Options:**

Fine-tune OCR processing to match your document types and quality requirements. **Image Enhancement** preprocessing improves OCR accuracy by applying contrast adjustment, noise reduction, and sharpening filters before text extraction, particularly beneficial for scanned documents.

**Auto-Rotation** detects and corrects document orientation automatically, ensuring text is properly aligned for optimal recognition accuracy. Users can set a **Confidence Threshold** to define the minimum acceptable confidence level for OCR results, with lower thresholds accepting more text but potentially including errors.

The **Processing Priority** setting determines your position in the OCR queue, with higher priority users getting faster processing during peak times. The system also offers **Deskewing** correction for slightly tilted scans, **Background Removal** for better text isolation, and **Resolution Enhancement** for low-quality images.

#### Search Preferences

**Display Settings:**

The search page chooses the page size and snippet length for each search. The **Fuzzy Search Threshold** (0.0 to 1.0, default 0.5) sets how closely a word must be spelled like the query for Similar spelling search to match it: lower it to tolerate more spelling variations and OCR errors, raise it towards 1.0 to accept only close spellings.

You can enable or disable **Search History** based on privacy preferences and whether you want quick access to previous queries. Additionally, the interface provides **Highlight Colors** customization, **Preview Pane** sizing options, and **Result Grouping** preferences for organizing large result sets.

**Search Behavior:**
- **Default Sort Order**: Relevance, date, filename, size
- **Auto-Complete**: Enable search suggestions
- **Real-time Search**: Search as you type functionality

#### File Processing

**Upload Settings:**

Configure default behaviors for document uploads to streamline your workflow. **Default File Types** sets your preferred formats for the upload interface, pre-selecting common types you work with while hiding others to reduce clutter.

**Auto-OCR** configuration determines whether uploaded images and PDFs are automatically queued for text extraction, saving manual steps for documents that always need processing. The **Duplicate Handling** policy defines system behavior when uploading files that already exist - options include versioning, replacement, or rejection with user notification.

Personal **File Size Limits** can be set within system maximums, helping manage storage quotas and preventing accidental uploads of extremely large files. The system also supports **Upload Folders** for automatic organization, **Metadata Templates** for consistent tagging, and **Processing Rules** for document-type-specific workflows.


#### Interface Preferences

**Display Options:**

Personalize the visual interface to match your preferences and regional standards. **Theme** selection between light and dark modes reduces eye strain during extended use, with automatic switching based on time of day available as an option.

Set your **Timezone** to ensure all timestamps display in your local time, preventing confusion when coordinating with global teams or reviewing audit logs. **Date Format** preferences let you choose between various international formats (MM/DD/YYYY, DD/MM/YYYY, YYYY-MM-DD) matching your regional conventions.

The **Language** setting controls the interface language independently from OCR language settings, supporting multilingual users who process documents in different languages than their preferred interface. Additional display options include **Font Size** adjustments for accessibility, **Contrast Mode** for visual impairments, and **Compact View** for information-dense displays.

**Navigation:**
- **Default View**: List or grid view for document browser
- **Sidebar Collapsed**: Default sidebar state
- **Items Per Page**: Default pagination size

#### Notification Settings

**Notification Types:**

Stay informed about important events without constantly monitoring the system. **OCR Completion** notifications alert you when document processing finishes, particularly useful for large batches or priority documents that need immediate attention.

**Source Sync** notifications keep you updated on synchronization events from WebDAV, S3, or local folder sources, including new documents discovered and sync failures. **System Alerts** deliver important messages about maintenance windows, feature updates, or system-wide issues affecting service availability.

**Storage Warnings** proactively notify you when approaching storage quotas or when disk space is running low, giving time to clean up or request quota increases. The system also supports **Collaboration Notifications** for shared documents, **Security Alerts** for suspicious activity, and **Workflow Notifications** for document approval processes.

**Delivery Methods:**
- **In-App Notifications**: Browser notifications within Readur
- **Email Notifications**: Email delivery for important events (future)
- **Desktop Notifications**: Browser push notifications (future)

### Source-Specific Settings

**WebDAV Preferences:**
- **Connection Timeout**: How long to wait for WebDAV responses
- **Retry Attempts**: Number of retries for failed downloads
- **Sync Schedule**: Preferred automatic sync frequency

**Local Folder Settings:**
- **Watch Interval**: How often to scan local directories
- **File Permissions**: Permission handling for processed files
- **Symlink Handling**: Follow symbolic links during scans

### Saving and Applying Settings

### Saving and Applying Settings

The settings system is designed for immediate feedback and minimal disruption. Start by modifying your preferences in the settings interface, where changes are validated in real-time with helpful hints for optimal configurations.

Once you're satisfied with your changes, click "Save Settings" to apply them. The system performs validation and saves your preferences to the database with automatic backup of previous settings. Most settings take effect immediately without requiring any additional action, allowing you to see results right away.

However, some settings - particularly those affecting authentication, session management, or fundamental interface changes - may require you to log out and back in for full application. The interface clearly indicates which settings require a session refresh, and you'll receive a notification if a re-login is needed for your changes to take complete effect.

## OIDC/SSO Integration

### Overview

OIDC integration allows users to authenticate using their corporate credentials without creating separate passwords for Readur.

### User Experience with OIDC

#### First-Time Login

#### First-Time Login

The first-time OIDC login experience is designed to be seamless and secure. When a new user clicks "Login with SSO" on the login page, they're immediately redirected to their corporate identity provider (such as Azure AD, Okta, or Google Workspace) where they're already familiar with the interface.

The user authenticates using their standard corporate credentials, potentially benefiting from single sign-on if they're already logged into other corporate applications. After successful authentication, Readur automatically creates a user account using information provided by the OIDC provider, including username, email, and display name.

The user is then logged in and can immediately start using Readur without any additional registration steps. Behind the scenes, the system has created their profile, assigned default permissions, and initialized their workspace. This automatic provisioning eliminates manual account creation while maintaining security through corporate identity verification.

#### Subsequent Logins

#### Subsequent Logins

Returning users experience an even smoother authentication process. Clicking "Login with SSO" triggers an automatic redirect to the identity provider, where the system recognizes the returning user.

If the user is already authenticated with their identity provider (common in corporate environments), single sign-on eliminates the need to re-enter credentials. The identity provider simply confirms the existing session and redirects back to Readur with authentication tokens.

This results in near-immediate access to Readur, often taking just seconds from click to dashboard. The seamless experience encourages regular use while maintaining security through centralized authentication management. The system also updates user profile information during each login, ensuring email addresses and display names stay synchronized with corporate directory changes.

### OIDC User Account Details

**Automatic Account Creation:**

OIDC authentication streamlines user provisioning through intelligent claim mapping. The **Username** is automatically derived from the OIDC `preferred_username` claim when available, falling back to the `sub` claim if needed, ensuring unique identification even when preferred usernames aren't provided.

The system extracts the user's **Email** from the standard `email` claim. New OIDC users receive the default **Role** of "User" for security; roles are not synchronised from the directory.

The API reports each account's **Auth Provider** (`local` or `oidc`), and the external identity is stored as the **OIDC Subject** with its **OIDC Issuer**.

**Identity Mapping:**
- **OIDC Subject**: Unique identifier from identity provider
- **OIDC Issuer**: Identity provider URL
- **Linked Accounts**: Maps OIDC identity to Readur user

### Mixed Authentication Environments

Readur supports both local and OIDC users in the same installation:

### Mixed Authentication Environments

Readur's flexible authentication system supports both local and OIDC users simultaneously, providing operational flexibility. **Local Admin Accounts** remain available for initial system setup, emergency access when OIDC providers are unavailable, and system maintenance tasks that might require authentication during provider outages.

**OIDC User Accounts** serve regular enterprise users, providing seamless integration with corporate identity management and centralized password policies. Administrators can disable an account, which also blocks its OIDC sign-in. This dual approach ensures business continuity while leveraging enterprise authentication.

**Roles** are chosen when an account is created, for both authentication types. `OIDC_LINK_EXISTING_BY_EMAIL` controls whether an existing account whose verified email matches the OIDC identity is linked at first OIDC login. Group-based role mapping, conditional access policies and a built-in audit trail are not implemented; shared label access is controlled separately through groups and grants (see [Groups and Shared Labels](#groups-and-shared-labels)).

### OIDC Configuration

See the detailed [OIDC Setup Guide](oidc-setup.md) for complete configuration instructions.

## Security Best Practices

### Password Security

**For Local Accounts:**

Protecting local accounts requires disciplined password management practices. **Use Strong Passwords** with a minimum of 12 characters combining uppercase and lowercase letters, numbers, and symbols. Consider using passphrases that are both memorable and secure, like "Coffee$Sunrise7Beach!Waves".

**Regular Rotation** of passwords reduces the risk window if credentials are compromised. Establish a rotation schedule based on account privilege levels - monthly for admin accounts, quarterly for regular users. The system can enforce password expiration policies to ensure compliance.

**Unique Passwords** are critical - never reuse passwords from other systems, as a breach elsewhere could compromise Readur access. Use a password manager to generate and store unique credentials for each system. For **Admin Passwords**, implement extra-strong requirements such as 16+ characters and consider using hardware tokens or certificate-based authentication for the highest privilege accounts. Additionally, implement **Password History** enforcement to prevent reuse and consider **Multi-factor Authentication** for sensitive accounts.

### JWT Token Security

**Token Management:**

Sign-in returns a JWT that the frontend keeps in `localStorage` and sends as `Authorization: Bearer`. The token is not encrypted by Readur.

**Automatic Expiration** follows `JWT_TTL_HOURS` (12 by default, up to 30 days) and is checked on every request. Signing out, changing a password or deactivating the account bumps the user's `token_version`, which invalidates every session token already issued. There are no refresh tokens or per-device sessions.

**Secure Transmission** over HTTPS is recommended for production deployments. Tokens are signed with `JWT_SECRET` or the signing key stored in the database (see `readur rotate-jwt-secret`).

### Access Control

**Role Management:**

Effective access control starts with the **Principle of Least Privilege** - grant users only the minimum permissions necessary for their job functions. Start with restrictive permissions and add capabilities as needed, rather than starting with broad access and trying to restrict later.

**Regular Review** of user roles and permissions ensures access remains appropriate as job responsibilities change. Schedule quarterly reviews where managers verify their team members' access levels, and automatically flag accounts that haven't been accessed in 30+ days.

Carefully control **Admin Accounts** by limiting their number to essential personnel only. Consider implementing temporary elevation for specific tasks rather than permanent admin rights. Implement **Account Deactivation** procedures for departed employees, including immediate access revocation, document ownership transfer, and audit log preservation. Additionally, maintain **Access Request Logs** for compliance and implement **Segregation of Duties** for sensitive operations.

### OIDC Security

**Provider Configuration:**

Secure OIDC integration requires careful attention to configuration details. **Use HTTPS** for all OIDC endpoints without exception - this includes authorization, token, userinfo, and JWKS endpoints. Configure certificate validation and reject any downgrade attempts to HTTP.

**Client Secret Protection** is critical since these secrets grant application-level access to your identity provider. Store secrets in environment variables or secure vaults, never in code repositories. Rotate secrets regularly and monitor for unauthorized usage.

**Scope Limitation** follows the principle of least privilege - request only the OIDC scopes necessary for Readur functionality (typically openid, profile, and email). Avoid requesting unnecessary scopes that could expose sensitive information. Implement **Token Validation** by properly verifying signatures, checking token expiration, validating issuer and audience claims, and ensuring nonce values match to prevent replay attacks. Also configure **PKCE** for public clients and implement **State Parameter** validation for CSRF protection.

### Monitoring and Auditing

Readur logs its own events to stdout through `tracing` (failed sign-ins, rate limits, sync and OCR activity), filtered with `RUST_LOG`; the Prometheus endpoint exposes service metrics. There is no built-in audit trail of administrative actions or document access. Complement the application logs with the reverse proxy's access log, and restrict who can reach the metrics endpoints.

## Troubleshooting

### Common Authentication Issues

#### Local Login Problems

**Symptom**: "Invalid username or password"
**Solutions**:

Resolving local login issues requires systematic troubleshooting. First, **Verify credentials** by carefully checking the username and password, paying attention to common issues like caps lock, leading/trailing spaces, or confusion between similar characters (0/O, 1/l/I).

**Account existence** should be confirmed in the user management interface - search for the user by email or username to ensure the account was created successfully and hasn't been accidentally deleted. Check if the username format matches system requirements.

**Password reset** by an administrator can resolve forgotten password issues quickly (Settings → Users → Edit). For **Account status**, verify the account is active: failed sign-ins are rate-limited for a short time rather than locking the account. Also verify **Database Connectivity** isn't causing authentication failures and check if **Case Sensitivity** in usernames is causing issues.

#### OIDC Login Problems

**Symptom**: OIDC login fails or redirects incorrectly
**Solutions**:

OIDC login failures often stem from configuration mismatches that can be systematically resolved. **Check OIDC configuration** by verifying the client ID matches exactly what's registered with your provider, ensure the client secret hasn't been rotated without updating Readur, and confirm the issuer URL includes the correct protocol and path.

**Redirect URI** must match exactly between Readur and the identity provider, including protocol (http vs https), hostname, port, and path. Even trailing slashes can cause mismatches. Check the provider's application settings for the registered redirect URIs.

**Provider status** should be verified by checking the provider's status page for outages, testing the discovery endpoint directly with curl, and confirming the provider's certificates are valid and not expired. For **Network connectivity**, verify Readur can reach OIDC endpoints by testing from the server (not just your browser), checking firewall rules for outbound HTTPS, and ensuring DNS resolution works for the provider's domains. Additionally, verify **TLS Version** compatibility and check **Time Synchronization** between servers.

#### JWT Token Issues

**Symptom**: "Invalid token" or frequent logouts
**Solutions**:

JWT token issues often manifest as unexpected logouts or authentication errors. **Check system time** synchronization between all servers - even a few minutes of drift can cause token validation failures. Use NTP to maintain accurate time across your infrastructure.

**JWT secret** configuration must be consistent across all application instances. Verify the JWT_SECRET environment variable is set correctly, contains a sufficiently random value, and hasn't been accidentally changed during deployment. The secret must be at least 32 bytes long; a shorter value is ignored with a startup warning and the server falls back to the signing key stored in the database.

**Token expiration** after 24 hours is by design for security. If users report frequent logouts before this time, check for token validation issues, server restarts clearing in-memory state, or client-side storage problems. **Browser storage** issues can be resolved by clearing localStorage and cookies, then logging in fresh. Check browser console for storage quota errors or security restrictions. Also investigate **Clock Skew** tolerance settings and verify **Token Signature** algorithms match between signing and validation.

### User Management Issues

#### Cannot Create Users

**Symptom**: User creation fails
**Solutions**:

User creation failures can usually be traced to permission or data validation issues. **Admin permissions** are required for user creation - verify your account has the Admin role by checking your profile or asking another administrator to confirm your role assignment in the user management interface.

**Duplicate usernames** or email addresses will cause creation to fail with validation errors. Search existing users to ensure the username and email aren't already taken, including checking recently deleted users if soft-delete is enabled. The system enforces uniqueness on both fields.

**Database connectivity** issues can prevent user creation even with correct permissions. Check application logs for database connection errors, verify the database isn't in read-only mode, and ensure transaction logs haven't filled available disk space. For **Input validation**, confirm all required fields (username, email, password, role) are provided and meet validation requirements. Check for special characters that might need escaping and ensure email addresses are properly formatted. Also verify **Password Policy** compliance and check **Storage Quotas** haven't been exceeded.

#### User Settings Not Saving

**Symptom**: Settings changes don't persist
**Solutions**:

When user settings fail to save, investigate both client and server-side issues. **Check permissions** to ensure the user has the necessary rights to modify their settings - some organizations restrict certain settings to administrators only. Verify the user's session hasn't expired during editing.

**Database issues** can prevent settings from persisting even when the UI shows success. Verify the database has sufficient free space, check that the settings table isn't locked by long-running queries, and ensure the application has write permissions to the user preferences table. Review database logs for deadlocks or constraint violations.

**Browser issues** often cause settings to appear unsaved when they actually succeeded. Clear browser cache and cookies, try a different browser or incognito mode, and check for browser extensions that might interfere with form submission. **Network connectivity** problems during save operations can cause partial updates. Ensure a stable connection throughout the save process, check for proxy or firewall interference, and verify the request isn't timing out on slow connections. Also check **CSRF Token** validity and investigate **Session State** consistency.

### Role and Permission Issues

#### Users Cannot Access Features

**Symptom**: User reports missing functionality
**Solutions**:

Feature access issues typically stem from the account's role or from what is shared with it. **Check user role** in the user management interface to verify the correct role is assigned.

A `user` reads its own documents and the ones that carry a shared label one of its groups has a grant on; it changes only its own documents. Check **Group membership and label grants** in Settings → Groups and Settings → Labels (see [Groups and Shared Labels](#groups-and-shared-labels)) when a user misses a document or a category. **Feature availability** at the system level should be verified — ensure the feature isn't disabled in configuration (for example per-user watch directories, MCP, local sources).

#### Admin Access Problems

**Symptom**: Admin cannot access management features
**Solutions**:

Admin access problems require careful verification of authentication and authorization chains. **Role verification** should start by confirming the Admin role in the user management interface; a role cannot be changed after the account is created, so a missing Admin role means a different account is needed. Verify no administrator disabled the account.

**Token validity** is crucial for admin access - decode the JWT token (using jwt.io or similar tools) to check its expiry and signature. The user's role and active status are read from the database on every request, so a still-valid token stops working as soon as the account is deactivated or its sessions are revoked.

**Database consistency** between the user's role and what's being authorized should be verified by checking for any pending database migrations that might affect permissions. A **Login refresh** often resolves token-related issues - have the user completely log out (clearing all sessions), clear browser storage to remove stale tokens, then log in fresh to receive updated credentials.

### Performance Issues

#### Slow User Operations

**Symptom**: User management operations are slow
**Solutions**:

Slow user management operations can significantly impact administrator productivity. **Database performance** issues often cause slowdowns - analyze query execution plans for user-related queries, ensure indexes exist on frequently searched columns (username, email, role), and check for table bloat that might require maintenance.

**User count** impacts can be mitigated through pagination rather than loading all users at once. Implement lazy loading for user lists, add server-side filtering to reduce dataset size, and consider implementing virtual scrolling for large lists. Cache frequently accessed user data to reduce database load.

**Network latency** particularly affects OIDC operations where each user verification might require external API calls. Consider implementing batch operations for OIDC user updates, cache OIDC provider responses when appropriate, and use asynchronous processing for non-critical updates. **System resources** should be monitored during user operations - check if CPU spikes during user list generation, verify adequate memory for caching user data, and ensure disk I/O isn't bottlenecking database operations. Consider **Query Optimization** for complex permission checks and implement **Read Replicas** for user management queries.

## Next Steps

- Configure [OIDC integration](oidc-setup.md) for enterprise authentication
- Set up [sources](sources-guide.md) for document synchronization
- Review [security best practices](deployment.md#security-considerations)
- Explore [advanced search](advanced-search.md) capabilities
- Configure [labels and organization](labels-and-organization.md) for document management