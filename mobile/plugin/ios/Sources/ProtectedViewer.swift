// Protected PDFs (#183): Rupert tries the passwords it has and shows the
// document with PDFKit, since Quick Look can't be given a password. Reading
// only: nothing is saved, and there's no sharing or printing here (a document
// with the library's password is sent from the computer).

import Foundation
import PDFKit
import SwiftRs
import Tauri
import UIKit

struct PdfPasswordArgs: Decodable {
  let path: String
  let passwords: [String]
}

struct PdfPasswordResult: Encodable {
  let locked: Bool
  let index: Int?
}

struct ProtectedArgs: Decodable {
  let path: String
  let password: String
}

// MARK: - Commands

extension RupertPlugin {
  /// Whether a (downloaded) PDF needs a password, and which of those given
  /// opens it.
  @objc public func pdfPassword(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(PdfPasswordArgs.self)
    DispatchQueue.global(qos: .userInitiated).async {
      // One that can't be read at all is left to Quick Look.
      guard let document = PDFDocument(url: URL(fileURLWithPath: args.path)), document.isLocked
      else {
        invoke.resolve(PdfPasswordResult(locked: false, index: nil))
        return
      }
      let index = args.passwords.firstIndex { document.unlock(withPassword: $0) }
      invoke.resolve(PdfPasswordResult(locked: true, index: index))
    }
  }

  @objc public func previewProtected(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ProtectedArgs.self)
    let url = URL(fileURLWithPath: args.path)
    DispatchQueue.main.async {
      guard let presenter = self.manager.viewController else {
        invoke.reject("Rupert's window isn't ready.")
        return
      }
      guard let document = PDFDocument(url: url),
        !document.isLocked || document.unlock(withPassword: args.password)
      else {
        invoke.reject("The PDF couldn't be opened.")
        return
      }
      let viewer = ProtectedViewer(document, title: url.lastPathComponent)
      let shell = UINavigationController(rootViewController: viewer)
      shell.modalPresentationStyle = .fullScreen
      shell.view.tintColor = .rupert
      presenter.present(shell, animated: true)
      invoke.resolve()
    }
  }
}

// MARK: - Viewer

class ProtectedViewer: UIViewController {
  private let document: PDFDocument
  private let pages = PDFView()
  private let place = PageLabel()

  init(_ document: PDFDocument, title: String) {
    self.document = document
    super.init(nibName: nil, bundle: nil)
    self.title = title
  }

  required init?(coder: NSCoder) {
    fatalError("not from a storyboard")
  }

  override func viewDidLoad() {
    super.viewDidLoad()
    view.backgroundColor = .systemGroupedBackground
    pages.backgroundColor = .systemGroupedBackground
    pages.displayMode = .singlePageContinuous
    pages.displayDirection = .vertical
    pages.autoScales = true
    readOnly()
    pages.document = document
    pages.frame = view.bounds
    pages.autoresizingMask = [.flexibleWidth, .flexibleHeight]
    view.addSubview(pages)

    place.translatesAutoresizingMaskIntoConstraints = false
    place.isHidden = document.pageCount < 2
    view.addSubview(place)
    NSLayoutConstraint.activate([
      place.centerXAnchor.constraint(equalTo: view.safeAreaLayoutGuide.centerXAnchor),
      place.bottomAnchor.constraint(equalTo: view.safeAreaLayoutGuide.bottomAnchor, constant: -8),
    ])
    NotificationCenter.default.addObserver(
      self, selector: #selector(showPlace), name: .PDFViewPageChanged, object: pages)
    showPlace()

    navigationItem.leftBarButtonItem = UIBarButtonItem(
      barButtonSystemItem: .done, target: self, action: #selector(close))
    if #available(iOS 26.0, *) {
      // Filled there, with a white mark: the dark brown in both appearances.
      navigationItem.leftBarButtonItem?.tintColor = .rupertBrown
    }
    if #available(iOS 16.0, *) {
      pages.isFindInteractionEnabled = true
      navigationItem.rightBarButtonItem = UIBarButtonItem(
        barButtonSystemItem: .search, target: self, action: #selector(searchText))
    }
  }

  /// Form fields can't be filled in: nothing would be saved.
  private func readOnly() {
    for i in 0..<document.pageCount {
      for field in document.page(at: i)?.annotations ?? [] where field.type == "Widget" {
        field.isReadOnly = true
      }
    }
  }

  @objc private func showPlace() {
    guard let page = pages.currentPage else { return }
    place.text = "\(document.index(for: page) + 1) / \(document.pageCount)"
  }

  @objc private func close() {
    dismiss(animated: true)
  }

  @objc private func searchText() {
    if #available(iOS 16.0, *) {
      pages.findInteraction.presentFindNavigator(showingReplace: false)
    }
  }
}

/// "2 / 5", on a small rounded background.
class PageLabel: UILabel {
  private let inset = UIEdgeInsets(top: 4, left: 10, bottom: 4, right: 10)

  override init(frame: CGRect) {
    super.init(frame: frame)
    font = .preferredFont(forTextStyle: .footnote)
    adjustsFontForContentSizeCategory = true
    textColor = .secondaryLabel
    backgroundColor = .secondarySystemBackground
    layer.cornerRadius = 10
    clipsToBounds = true
  }

  required init?(coder: NSCoder) {
    fatalError("not from a storyboard")
  }

  override func drawText(in rect: CGRect) {
    super.drawText(in: rect.inset(by: inset))
  }

  override var intrinsicContentSize: CGSize {
    let size = super.intrinsicContentSize
    return CGSize(
      width: size.width + inset.left + inset.right, height: size.height + inset.top + inset.bottom)
  }
}

// MARK: - Colors

extension UIColor {
  /// The app's accents, as in `app.css`.
  static let rupertBrown = UIColor(red: 0x8a / 255, green: 0x5a / 255, blue: 0x2b / 255, alpha: 1)
  static let rupertTan = UIColor(red: 0xd4 / 255, green: 0xa3 / 255, blue: 0x73 / 255, alpha: 1)
  static let rupert = UIColor { $0.userInterfaceStyle == .dark ? rupertTan : rupertBrown }
}
