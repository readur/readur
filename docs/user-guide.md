# User Guide

This guide walks you through everything you need to know to effectively use Readur for managing, searching, and organizing your documents. Whether you're new to document management systems or coming from another platform, you'll find practical guidance for making the most of Readur's features.

## Table of Contents

- [Getting Started](#getting-started)
- [Supported File Types](#supported-file-types)
- [Using the Interface](#using-the-interface)
  - [Dashboard](#dashboard-overview)
  - [Document Management](#document-management)
  - [Advanced Search](#advanced-search)
  - [Sources and Synchronization](#sources-and-synchronization)
- [Document Upload](#document-upload)
- [OCR Processing](#ocr-processing)
- [Search Features](#search-features)
- [Labels and Organization](#labels-and-organization)
- [Document Metadata](#document-metadata)
- [Sharing Documents](#sharing-documents)
- [Comments](#comments)
- [User Management](#user-management)
- [User Settings](#user-settings)
- [API Keys](#api-keys)
- [Tips for Best Results](#tips-for-best-results)

## Getting Started

When you first access Readur, navigate to your installation URL (typically `http://localhost:8000` for local installations) and log in with the admin credentials. The username is `admin` and the password is either the `ADMIN_PASSWORD` your administrator configured or, if none was set, a random password generated on first startup and written to a file (`/app/uploads/.readur/initial-admin-password` in the Docker image; read it with `docker compose exec readur cat /app/uploads/.readur/initial-admin-password`). The password is not written to the logs. Change it after your first sign-in and delete the file.

Take a moment to configure your user preferences through the settings menu. If you work with documents in languages other than English, set your preferred OCR language now - this will improve text extraction accuracy for your documents. You can also adjust search settings and display preferences to match how you like to work.

To get familiar with Readur, try uploading your first document. You can either drag and drop a file onto the upload area or use the upload button to select files. After uploading, wait for the OCR processing to complete (you'll see a progress indicator), then try searching for text you know is in the document. This will give you a feel for how Readur extracts and indexes content.

## Supported File Types

| Type | Extensions | OCR Support | Notes |
|------|-----------|-------------|-------|
| **PDF** | `.pdf` | ✅ | Text extraction + OCR for scanned pages |
| **Images** | `.png`, `.jpg`, `.jpeg`, `.tiff`, `.bmp`, `.gif` | ✅ | Full OCR text extraction |
| **Text** | `.txt`, `.rtf` | ❌ | Direct text indexing |
| **Office** | `.doc`, `.docx` | ⚠️ | Limited support |

## Using the Interface

### Dashboard Overview

The dashboard gives you a quick view of your document system's health and activity. You'll see statistics about how many documents you have, how much storage you're using, and the status of any OCR processing currently running. The recent activity timeline shows what's been happening in your system, which is helpful for tracking when documents were uploaded or processed.

From the dashboard, you can quickly upload new documents, use the search bar to find content, and access your most recently viewed documents. Any system notifications or alerts will also appear here, keeping you informed about important events or issues that need attention.

### Document Management

#### Choosing Your View

Readur offers two ways to view your documents, and you can switch between them using the view selector in the top toolbar. List view shows detailed information in a table format with columns for file name, upload date, size, type, and processing status. This view is ideal when you need to see metadata at a glance or work with large numbers of documents.

Grid view displays visual thumbnails of your documents, making it easier to identify files by their content. This view works particularly well when you're looking for a specific document and can recognize it visually, or when you want to browse through documents more casually.

#### Organizing Your Documents

You can sort your documents by upload date (newest or oldest first), file name alphabetically, file size, document type, or OCR processing status. This flexibility helps you find what you're looking for whether you remember when you uploaded something, what it was called, or what type of file it was.

Filtering helps narrow down large document collections. Filter by file type if you're only looking for PDFs or images, by OCR status to see which documents still need processing, by date range to find documents from a specific time period, by the labels you've applied, by your own [metadata fields](#document-metadata), or by source if you want to see only documents from a particular watch folder or sync source.

#### Working with Multiple Documents

When you need to perform actions on several documents at once, use the checkboxes to select them. You can then add labels, [change a metadata value](#changing-several-documents), run OCR again, download the files one after another, or delete the documents. Labels can only be removed one document at a time.

### Advanced Search

Readur's search capabilities are designed to help you find documents quickly, even when you can't remember exact details.

#### How Search Works

The full-text search looks through all the text extracted from your documents (including OCR text); it does not search file names or labels, which you narrow down with filters instead. It automatically handles word variations (stemming): when you search for "running," it will also find documents containing "run" or "runs."

For exact phrase searches, use Exact phrase mode, or put your terms in quotes like `"quarterly report"` in Operators mode. To exclude certain terms, use a minus sign in Operators mode: `invoice -draft` will find invoices but exclude any documents containing the word "draft."

#### Refining Your Search

Use the search filters to narrow down results when you have too many matches. Set a date range if you remember roughly when the document was created or uploaded. Filter by file type when you know you're looking for a PDF versus an image. You can also filter by the labels you've applied to documents or by which source they came from.

There is no syntax such as `tag:` or `type:` in the search box. Use the **Collection** filter for labels and the **Type** filter for file types, together with your search words. For example, search for `contract` and choose PDF under **Type**.

### Sources and Synchronization

Readur can automatically import documents from external storage systems, saving you from manually uploading files. This feature works with WebDAV servers (like Nextcloud or ownCloud), local folders and network mounts, and S3-compatible storage services. The process is non-destructive, meaning your original files stay exactly where they are while Readur maintains its own searchable copies.

Sources sync on schedules you configure, and Readur monitors the health of these connections to alert you if something goes wrong. The system is smart about avoiding duplicate work - it only processes new or changed files during each sync, and it integrates seamlessly with OCR processing.

#### Source Types You Can Use

WebDAV sources connect to cloud storage services like Nextcloud, ownCloud, or any generic WebDAV server. This is useful when your organization stores documents in a shared cloud system. Local folder sources monitor directories on your server's filesystem or mounted network drives, perfect for traditional file server setups. S3 sources work with Amazon S3 or compatible services like MinIO and DigitalOcean Spaces, giving you cloud-scale document storage.

#### Setting Up a Source

To add a source, go to Settings → Sources and click "Add Source." Choose your source type and provide the connection details and credentials. Test the connection to make sure Readur can access your storage, then configure which folders to monitor and how often to sync. You can set different sync schedules for different sources based on how frequently they receive new documents.

> 📖 **For comprehensive source configuration**, see the [Sources Guide](sources-guide.md)

## Document Upload

### Getting Documents into Readur

The most straightforward way to add documents is through manual upload. Click the upload button or simply drag files from your file manager directly onto the upload area. You can select single files or multiple files at once, and you have the option to add labels during the upload process, which helps with organization right from the start.

Drag and drop works from anywhere on the document list page, making it convenient to add files while you're browsing your existing documents. You can drop multiple files simultaneously, and Readur will queue them all for processing.

Keep in mind the system's upload limits, which are typically configured for a maximum file size of 50MB by default (though this can be adjusted by your administrator). You can upload up to 100 files in a single batch, and all the file types listed in the supported formats table are accepted.

## OCR Processing

### How OCR Works in Readur

After you upload a document, OCR processing starts automatically in the background. You don't need to do anything - Readur handles the entire process. The system uses a priority queue that processes smaller files first, so quick documents finish in seconds while larger batches work through the queue efficiently.

### Configuring OCR Settings

You can adjust OCR settings to improve accuracy for your specific use case. Choose from over 100 languages - Readur will auto-detect in many cases, but setting your preferred language explicitly helps with accuracy. Enable image preprocessing to enhance scanned documents with poor quality, and turn on auto-rotation to correct documents that were scanned upside down or sideways. You can also balance the quality setting between speed and accuracy based on your priorities.

### Understanding OCR Status

Each document shows its OCR status with clear indicators. A green indicator means text extraction is complete and the document is fully searchable. Yellow indicates processing is currently in progress. Red means there was an error during processing (often due to very poor image quality or unsupported content), and white means the document is waiting in the queue to be processed. You can always trigger reprocessing if needed from the document's detail page.

## Search Features

Readur's search system gives you multiple ways to find documents, from simple keyword searches to complex queries with boolean logic.

### Different Ways to Search

Simple search (**All words**) works for most situations: type what you're looking for and Readur finds documents containing every word, handling word variations such as plurals. To find an exact phrase, switch the search to **Exact phrase** mode (or use quotes in **Operators** mode, like `"quarterly report"`). **Similar spelling** (fuzzy) mode tolerates typos and OCR slips: it finds documents of any length containing a word spelled close to the query (`invoce` finds "invoice"), ranked by how close the spelling is. How close is close enough is your fuzzy search threshold in Settings. When you need precise control, switch the search to **Operators** (boolean) mode and combine terms with AND, OR and NOT. Search looks at a document's extracted and OCR text, not its file name or labels; use filters for those.

### Boolean (Operators) Search

In Operators mode these symbols and keywords have a meaning; everything else is a search word:

| Write | To find |
|-------|---------|
| `invoice paid`, `invoice & paid`, `invoice AND paid` | Documents with both words |
| `invoice \| receipt`, `invoice OR receipt` | Documents with either word |
| `contract !draft`, `contract NOT draft`, `contract -draft` | Documents with "contract" but not "draft" |
| `(budget \| financial) & 2024` | Groups: either word, and also "2024" |
| `"project status"` | The exact phrase |
| `proj*` | Words starting with "proj" (project, projects, projection) |
| `total <-> due` | "due" directly after "total" |

AND binds tighter than OR: `invoice | receipt paid` finds "invoice", or "receipt" together with "paid". `AND`, `OR` and `NOT` work in any case, and a minus only excludes when attached to the next word (`e-mail` is one word). A mistyped query never fails: a dangling operator is ignored and an unclosed parenthesis or quote is closed for you. The [Advanced Search Guide](advanced-search.md#boolean-search-logical-operators) lists every operator.

### Using the Search Interface

The quick search bar in the header gives you instant access from any page. As you type, it shows results immediately with text snippets from matching documents. For more complex searches, use the advanced search page where you can access all filtering options, save frequently used searches, and export your results. The advanced page also tracks your search history and provides analytics about what you search for most often.

### Filtering Your Results

When your search returns too many results, filters help narrow things down. Filter by file type when you know you're looking for a PDF versus an image. Set date ranges to find documents from specific time periods. Use label filters to search within documents you've categorized. Filter by source if you want results from only specific sync sources. You can also filter by file size ranges or OCR processing status.

### Search Techniques That Work

For exact phrases, use Exact phrase mode, or quotes in Operators mode: `"project status"` finds that specific phrase rather than documents containing both words separately. Combine text searches with filters for more precise results - search for "budget" and filter by file type "PDF" to find budget PDFs specifically. In Operators mode, use a trailing `*` when you're not sure of a word's ending: `proj*` matches project, projects, and projection. There is no field syntax such as `filename:report` or `label:urgent`: filter by label, type, status, source or date instead. For complex needs, use boolean logic: `(budget OR financial) AND 2024` finds documents containing either "budget" or "financial" that also contain "2024."

> 🔍 **For detailed search techniques**, see the [Advanced Search Guide](advanced-search.md)

## Labels and Organization

Labels are your primary tool for organizing documents in Readur. Unlike traditional folder systems where a file can only be in one place, labels let you apply multiple categories to the same document. A single invoice could be labeled as "Finance," "2024," "Quarterly," and "Approved" simultaneously, making it findable through any of those organizational schemes.

### Understanding Label Types

Every label belongs to your account. You start with five (Important, To Review, Archive, Work and Personal), and you can rename, recolour or delete them like any label you create. Use labels in searches and filters to narrow down your documents.

You can assign colors to your labels for visual organization. This becomes particularly helpful when you're scanning through document lists - important documents with red labels stand out immediately, while routine items might use neutral colors. The system also supports hierarchical labels where you can create categories and subcategories for complex organizational schemes.

### Creating and Managing Your Labels

There are several ways to create labels depending on when you think of them. During upload, you can create and assign labels as you add documents, which helps establish organization from the start. You can also create labels through the Settings → Labels page, which is useful for planning your organizational structure before you start labeling documents.

When viewing individual documents, you can add labels directly from the document detail page. This approach works well when you discover new categorization needs while reviewing content. For efficiency with multiple documents, use bulk operations to create and assign labels to entire sets of documents at once.

Managing labels is straightforward - you can rename labels and all associated documents update automatically. There is no merge function; to combine two labels, see [Combining Labels](labels-and-organization.md#combining-labels). Color management helps maintain visual consistency across your label system.

### Developing Your Organization Strategy

Most successful Readur users develop a consistent labeling strategy that reflects how they actually think about and use their documents. Category-based organization works well for many use cases - you might create labels for different projects, departments, document types, or processing status. For example, a document could have labels like "Project Alpha," "Finance," "Contract," and "Final" all at once.

Time-based organization adds another valuable dimension. Consider creating labels for fiscal periods, project phases, or significant events. This approach makes it easy to find all documents related to a specific time frame, like "Q1 2024" or "Pre-Launch." You can combine time-based labels with category labels for powerful organization schemes.

> 🏷️ **For comprehensive labeling strategies**, see the [Labels and Organization Guide](labels-and-organization.md)

## Document Metadata

A label says what a document is. Metadata fields hold details about it, such as the supplier and the amount of an invoice. You define the fields yourself, fill them in for each document, and can then filter by them.

This section uses invoices as the example.

### Defining Fields

Fields are defined in **Settings → Document metadata**. There are two kinds:

- **General fields** apply to all your documents.
- **A label's fields** apply only to documents that carry the label.

For invoices, first create a label "Invoices" in **Settings → Labels**. Then add these fields with **Add field**, under **General fields** or under the label:

| Name | Applies to | Field type |
|------|------------|------------|
| Supplier | All documents | Text |
| Document date | All documents | Date |
| Tax ID | Invoices | Text |
| Invoice number | Invoices | Text |
| Amount | Invoices | Number |
| Currency | Invoices | Select, with the options EUR and USD |
| Paid | Invoices | Yes / No |

Use Text for a tax ID or an invoice number, even if it has only digits: a Number field drops leading zeros. For a Select field, enter one option per line.

The type of a field, and whether it is general or belongs to a label, cannot be changed later. You can change its name, its description and its options. An option cannot be removed or renamed while a document uses it. Deleting a field also deletes its values on every document. The [API Reference](api-reference.md#metadata-fields-and-values) lists the limits, such as the number of fields and the length of a text.

### Filling In Values

Open a document and choose the **Metadata** tab. It shows your general fields and the fields of the document's labels. If the invoice fields are missing, add the "Invoices" label first. Fill in the fields and click **Save**. To clear a value, empty the field, or choose **Not set** for a Select or Yes / No field.

Saving changes only the fields you edited. If you leave the document with unsaved changes, Readur asks first. If the document loses a field you have edited, for example because you take its label off, the tab names the field. What you entered is still there if the field returns before you close the document. If an assistant or another browser tab has changed a different field in the meantime, both changes are kept.

Type amounts with a decimal comma or a decimal point, whatever your language:

| You type | Saved as |
|----------|----------|
| `1234,56` or `1234.56` | 1234.56 |
| `1.234,56`, `1,234.56` or `1 234,56` | 1234.56 |
| `0,125` | 0.125 |
| `1.234` or `1,234` | Refused: it could mean 1234 or 1.234. Type `1234` or `1,2340` |
| `1234,567` | Refused for the same reason. Type `1234567` or `1234,5670` |

A number is refused when its only separator is a comma or point with exactly three digits after it, unless only zeros come before it. Leave out the currency sign, and use at most 15 digits. A value that cannot be read is marked with an error, and nothing is saved until you correct it.

Only the owner of a document can change its metadata. Administrators can read it.

### Filtering by Metadata

In the library and on the search page, open the **Metadata** filter. Choose a field under **Add a filter**, enter what to look for, and click **Apply**. What you can enter depends on the type of the field:

| Field type | You can filter by |
|------------|-------------------|
| Text | **Contains**: a text in the value, in upper or lower case |
| Number, Date | **From**, **To** or both |
| Select | **Is** or **Is not**, and one of the options |
| Yes / No | **Yes**, **No** or **No or not set** |

Every field also offers **No value**, which finds the documents where it is not filled in. For a Select field it is under **Is**.

For example, to find what you still owe one supplier from the third quarter, add these conditions, with **Apply** after each one:

1. Supplier: **Contains** `example supplies`
2. Document date: **From** 1 July, **To** 30 September
3. Amount: **From** 1000
4. Paid: **No or not set**

Choose **No or not set** rather than **No** here. **No** finds only invoices that someone has marked as not paid, and misses those where nobody has filled in the field.

A document must meet all conditions; there is no "or" between them. You can combine up to 10, and a range with both ends counts as two. If you add a condition for a field that already has one, the new one replaces it, with two exceptions:

- Several **Contains** conditions for a field are kept together, and so are several **Is not** conditions.
- Adding the other end of a range keeps the end you already have, unless the start would then lie after the end.

A filter on a label's field only finds documents that carry the label, so **No value** for Amount lists invoices without an amount, not every other document.

The filters are part of the page address, so you can bookmark them. If the metadata part of such a link is damaged, the list shows no documents and the Metadata filter shows the condition "Unreadable filter". Remove it to see documents again.

### Changing Several Documents

To mark a batch of invoices as paid:

1. Tick the invoices in the list and click **Edit metadata**. The button appears once you have defined a metadata field.
2. Under **Field**, choose Paid.
3. Leave **Set a value** selected, and choose Yes under **Value**. This replaces the value of documents that already have one.
4. Click the button at the bottom, which says what will happen, such as **Set Paid on 30 documents**.

To remove a value instead, choose **Clear the value** in step 3. The button then says **Clear Paid on 30 documents**.

- The change applies to the documents you selected on the current page, not to every document the filter finds. A page shows at most 100 documents.
- **Field** offers your general fields and the fields of labels that every selected document carries. If Paid is missing, at least one selected document does not have the "Invoices" label.
- All selected documents are changed or, if the server refuses one of them, none.
- You can only change your own documents. This also holds for administrators.

### When You Remove or Delete a Label

Taking the "Invoices" label off a document hides its invoice values; they come back when you add the label again. Deleting the label in the settings deletes its fields and their values on all documents for good. See [Metadata Fields of a Label](labels-and-organization.md#metadata-fields-of-a-label).

## Sharing Documents

Readur lets you share documents with people who don't have a Readur account by creating shared links. Each shared link generates a unique, unguessable URL that provides access to a specific document.

### Creating a Shared Link

From any document's detail page, use the "Share" action to open the shared link dialog. You can configure:

- **Password protection** — Require a password to access the document. The recipient will need to enter this password before they can view or download the file.
- **Expiration date** — Set when the link should stop working. After this date, the link returns an "expired" message.
- **Maximum views** — Limit how many times the document can be downloaded or viewed through this link. Once the limit is reached, the link becomes inactive.

After creating the link, copy the generated URL and share it with your recipient via email, chat, or any other channel.

### Managing Shared Links

The shared links manager (accessible from the document detail page) shows all active links for a document with their current status:

- **Active** — The link is working and accessible
- **Expired** — The link passed its expiration date
- **Revoked** — You manually disabled the link

You can see view counts for each link and revoke any link at any time. Revoking a link immediately prevents further access — anyone who tries to use the link will see a "revoked" message.

### Admin Capabilities

Administrators can view and manage all shared links across all users, not just their own. This is useful for security audits or when you need to revoke a link created by another user.

### Security Considerations

- Shared link tokens are 256-bit cryptographically random values, making them practically impossible to guess
- Passwords are stored using bcrypt hashing and never transmitted in plain text
- Public endpoints are rate-limited to prevent brute-force password guessing
- Shared links inherit no other permissions — recipients can only view or download the specific shared document

## Comments

You can leave comments on any document you have access to. Comments help teams collaborate by discussing document contents, flagging issues, or leaving notes for future reference.

### Adding Comments

Open a document's detail page and navigate to the Comments tab. Type your comment in the text field and submit. Comments support plain text up to 10,000 characters.

### Replying to Comments

Click the reply button on any comment to respond directly. Replies are shown threaded under the original comment. Readur supports one level of threading — you can reply to a comment, but not to a reply.

### Editing and Deleting

You can edit or delete your own comments at any time. Edited comments are marked with an "edited" indicator. Administrators can delete any comment for moderation purposes, but cannot edit other users' comments.

### Visibility

Comments are visible to anyone who has access to the document. If you're an admin, you can see comments on all documents. Regular users only see comments on their own documents.

## User Management

Readur offers flexible user management that works for both small teams and large organizations. You can use simple username and password authentication for straightforward setups, or integrate with enterprise identity providers for seamless single sign-on in corporate environments.

### Authentication Options

For most small to medium installations, local authentication provides everything you need. Users create accounts with usernames and passwords, which Readur stores securely using industry-standard bcrypt hashing. Accounts are admin-created by default. Setting `ALLOW_REGISTRATION=true` lets users register themselves; those accounts stay disabled until an administrator approves them in user management.

Enterprise environments often benefit from OIDC/SSO integration, which lets users authenticate with their existing corporate credentials. Readur supports major identity providers including Microsoft Azure AD, Google Workspace, Okta, Auth0, and Keycloak. When someone logs in for the first time through SSO, Readur automatically creates their account, streamlining the onboarding process.

### Understanding User Roles

Readur uses a straightforward two-tier permission system. Regular users can upload and manage documents, search through the collection, configure their personal settings, create and manage labels, and set up their own document sources. This covers everything most users need for daily document management.

Administrators have additional capabilities for system management. They can create, modify, and delete user accounts, configure global system settings, assign user roles, and monitor system health and performance. The admin role is designed for technical staff who need to maintain the Readur installation.

### Managing Users as an Administrator

The user management interface in Settings → Users gives administrators full control over user accounts. You can create new users and assign them roles immediately, modify existing user information including passwords and roles, and get an overview of all users with their creation dates and current roles.

The system handles both local and OIDC users seamlessly - you can have some users authenticate locally while others use corporate SSO, all managed through the same interface. For efficiency, bulk operations let you perform actions on multiple users simultaneously.

### Supporting Mixed Authentication

Many organizations start with local authentication and later add SSO integration, or use both simultaneously. Readur handles this gracefully - you might maintain local admin accounts for system management while regular users authenticate through your corporate identity provider. Role assignment works the same way regardless of how someone authenticates, giving you consistent permission management across all authentication methods.

> 👥 **For detailed user administration**, see the [User Management Guide](user-management-guide.md)
> 🔐 **For OIDC configuration**, see the [OIDC Setup Guide](oidc-setup.md)

## User Settings

### Customizing Your Experience

Readur provides several settings to tailor the interface to your preferences and workflow. Your display settings control how you see documents by default - choose between list view for detailed information or grid view for visual browsing. Set your interface language and time zone to ensure timestamps and dates appear correctly for your location.

Notification settings let you control how Readur alerts you about important events like completed OCR processing, sync status updates, or system messages. You can choose between email notifications, in-app alerts, or both, depending on how you prefer to stay informed.

### Optimizing OCR for Your Documents

Your OCR preferences significantly impact how well Readur processes your documents. Setting your default OCR language to match most of your content improves accuracy, though you can still specify different languages for individual uploads when needed. The processing priority setting affects how quickly your documents move through the OCR queue.

Image preprocessing options help with documents that aren't perfectly scanned. Enable this feature if you frequently work with photos taken by phone cameras or scans with poor lighting. Batch size limits control how many documents Readur processes simultaneously, which you might adjust based on your system's performance and your typical upload patterns.

### Configuring Search Behavior

The search page sets the number of results per page, the sort order and the snippet length for each search. The one saved search setting is the fuzzy search threshold (0.0 to 1.0, default 0.5) is how closely a word must be spelled like the query for Similar spelling mode to match it: higher accepts fewer spelling mistakes, 1.0 only the exact spelling, and lower values tolerate more but below about 0.3 start matching unrelated long documents (see the [Advanced Search Guide](advanced-search.md#fuzzy-search-similar-spelling)).

## API Keys

If you want to call Readur from a script, CLI, or automation without logging in each time, create a **personal API key**. Each key is a long-lived token that you send in the `Authorization: Bearer` header the same way the web UI sends your session token.

### Creating a key

1. Open **Settings → API Keys** and click **Create API Key**.
2. Give the key a name that reminds you what it's for (e.g. `backup-script`, `home-assistant`, `ci-uploader`).
3. Pick an expiration — 90 days is the default and a sensible choice. Shorter is safer; the maximum is 1 year. You can pick "Never" but it's not recommended.
4. Click **Create**. The full key is displayed **exactly once** in a dialog with a copy button — there is no way to retrieve it again later.

Paste the key into your password manager or secret store immediately. If you lose it, just revoke it and create a new one.

### Using a key

Send it in the `Authorization` header, exactly like a login token:

```bash
curl https://readur.example.com/api/documents \
  -H "Authorization: Bearer readur_pat_YOUR_KEY_HERE"
```

The key inherits your account's permissions — anything you can do in the UI, the key can do from a script.

### Managing your keys

Back on the **API Keys** tab you'll see each key's name, the first few characters of the token, when it was last used, and when it expires. Click the trash icon to revoke a key immediately; any script still using it will start getting 401 responses on the next request.

### Tips

- **One key per integration.** If the CI key leaks, you can revoke it without breaking your backup script.
- **Don't commit keys to git.** The `readur_pat_` prefix is deliberately recognizable to secret scanners (like GitHub's) so a commit that includes a key will typically get flagged — but it's easier to just not put it there.
- **Rotate on suspicion.** If a laptop is lost or a contractor leaves, revoke the relevant keys in Settings and reissue new ones.
- **Watch "Last used".** A key that hasn't been used in months is safer to revoke than to leave lying around.
- **Your admins can revoke keys too.** If an administrator suspects your account is compromised they can kill all your keys immediately — expect this during any incident response.

### Limits

- You can have **up to 20 active keys** at once. Revoke old ones first if you hit the cap.
- You can create **up to 10 keys per hour**. This limit only matters if you're scripting key creation.
- **Maximum lifetime: 365 days.** Longer than that isn't supported.

For the full API reference, see the [API Reference](api-reference.md#api-key-endpoints). For the security rationale, see the [Security Guide](security-guide.md#api-key-security).

## Tips for Best Results

### Getting the Most from OCR

The quality of your source documents dramatically affects OCR accuracy. When scanning documents, aim for 300 DPI or higher resolution - this provides enough detail for the OCR engine to distinguish individual characters clearly. Keep your scans straight and clean - skewed or dirty documents with spots and stains confuse the text recognition process.

For documents you photograph with a phone or camera, ensure even lighting across the entire page. Shadows and glare create areas where text becomes difficult to read. Black text on white backgrounds produces the most reliable results, though Readur can handle colored text and backgrounds with varying degrees of success.

### Organizing Files Effectively

Develop consistent naming conventions for your files before uploading them to Readur. Descriptive, consistent file names make documents easier to identify even before OCR processing completes. Instead of letting documents accumulate, upload them regularly to keep your system current and prevent overwhelming the OCR queue.

Apply labels immediately after uploading documents while the content is fresh in your mind. This practice ensures consistent organization and makes documents findable through multiple approaches. If you use watch folders or sync sources, organize them logically to reflect how you naturally categorize documents.

### Maximizing Search Effectiveness

Combine text searches with filters to get more precise results, especially when working with large document collections. Bookmark a search you use often: its address holds the search words and the filters. The operators of [Operators mode](#boolean-operators-search) help as your document collection grows.

Keep an eye on processing status to ensure all documents have been indexed. Unprocessed documents won't appear in search results, which can be confusing if you're expecting to find recently uploaded content.

### Optimizing System Performance

Upload similar documents together when possible - this helps the OCR system optimize its processing approach for consistent document types. For large batches of documents, consider uploading during off-peak hours to avoid impacting other users or system responsiveness.

Monitor the OCR queue status regularly, especially after large uploads. If you notice persistent backlogs, you might need to adjust your upload timing or discuss resource allocation with your system administrator. Periodically review your document collection and remove outdated files to keep storage usage reasonable and search results relevant.

## Troubleshooting

### When OCR Isn't Working

If documents aren't being processed for OCR, start by checking that your files are within the configured size limits and in supported formats. The system only processes file types it recognizes, so unusual extensions or corrupted files might be ignored. Verify that the OCR service is actually running by checking the system status page or asking your administrator.

Sometimes OCR appears stuck when it's actually working through a large backlog. Check the processing queue to see how many documents are waiting ahead of yours. Very large files or high-resolution images take significantly longer to process than text documents.

### When Search Isn't Finding Documents

The most common search problem is looking for content in documents that haven't finished OCR processing yet. Check that the documents you're searching have green status indicators showing successful text extraction. If OCR failed (red indicator), the document text won't be searchable.

Review your search syntax if you're using advanced operators - misplaced quotes or boolean operators can prevent matches. When in doubt, try simpler, broader search terms first, then add complexity once you're getting basic results.

### When Performance Is Slow

System slowness usually relates to resource allocation and concurrent processing. If searches are slow, your document collection might have grown beyond the database's current indexing capacity. If uploads and OCR processing are slow, check whether too many concurrent jobs are running for your system's CPU and memory resources.

Large file uploads can temporarily impact performance for other users. Consider spreading large upload sessions across time or scheduling them during low-usage periods. Your system administrator can adjust memory limits and concurrent processing settings to better match your hardware capabilities.

## Next Steps

### Explore Advanced Features

- [🔗 Sources Guide](sources-guide.md)  
  Set up WebDAV, Local Folder, and S3 synchronization
  
- [🔎 Advanced Search](advanced-search.md)  
  Master search modes, syntax, and optimization
  
- [🏷️ Labels & Organization](labels-and-organization.md)  
  Implement effective document organization
  
- [👥 User Management](user-management-guide.md)  
  Configure authentication and user administration
  
- [🔐 OIDC Setup](oidc-setup.md)  
  Integrate with enterprise identity providers

### System Administration

- [📦 Installation Guide](installation.md)  
  Full installation and setup instructions
  
- [🔧 Configuration](configuration.md)  
  Environment variables and advanced configuration
  
- [🚀 Deployment Guide](deployment.md)  
  Production deployment with SSL and monitoring
  
- [📁 Watch Folder Guide](WATCH_FOLDER.md)  
  Legacy folder watching setup

### Development and Integration

- [🔌 API Reference](api-reference.md)  
  REST API for automation and integration
  
- [🏗️ Developer Documentation](dev/README.md)  
  Architecture and development setup
  
- [🔍 OCR Optimization](dev/OCR_OPTIMIZATION_GUIDE.md)  
  Improve OCR performance
  
- [📊 Queue Architecture](dev/QUEUE_IMPROVEMENTS.md)  
  Background processing optimization