// BloodSim Zero-Xcode Expanded SwiftUI Module Interface (iOS 27.2 ABI-Verified)
//
// Synthesized and verified against Apple's real iOS 27.2 (24B8117) SwiftUI /
// SwiftUICore dyld shared cache binaries and iPhoneOS.sdk .tbd stubs.
//
// Every @frozen vs resilient declaration below has been verified by:
//   1. `ipsw swift-dump` reflection metadata from SwiftUICore & SwiftUI.
//   2. ARM64 entry-point disassembly (`llvm-objdump -d`) confirming exact
//      register-passing vs indirect (`x8` sret / pointer) ABI conventions.
//   3. Zero missing symbols verified by `llvm-nm -u` + `ld64.lld` link check
//      against the real iOS .tbd stubs.
//
// Compiled with `-enable-library-evolution -swift-version 5 -O -parse-as-library`.
// Result-builder methods and convenience concrete-type initializers are marked
// `@inlinable` so clients inline them with zero extra runtime symbol references;
// all other declarations link directly to Apple's on-device SwiftUI/SwiftUICore.

import CoreGraphics

// MARK: - Result Builders

@resultBuilder
public enum ViewBuilder {
  @inlinable public static func buildBlock() -> EmptyView { EmptyView() }

  @inlinable public static func buildBlock<Content: View>(_ content: Content) -> Content {
    content
  }

  @inlinable public static func buildBlock<C0: View, C1: View>(
    _ c0: C0, _ c1: C1
  ) -> TupleView<(C0, C1)> {
    TupleView((c0, c1))
  }

  @inlinable public static func buildBlock<C0: View, C1: View, C2: View>(
    _ c0: C0, _ c1: C1, _ c2: C2
  ) -> TupleView<(C0, C1, C2)> {
    TupleView((c0, c1, c2))
  }

  @inlinable public static func buildBlock<C0: View, C1: View, C2: View, C3: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3
  ) -> TupleView<(C0, C1, C2, C3)> {
    TupleView((c0, c1, c2, c3))
  }

  @inlinable public static func buildBlock<C0: View, C1: View, C2: View, C3: View, C4: View>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4
  ) -> TupleView<(C0, C1, C2, C3, C4)> {
    TupleView((c0, c1, c2, c3, c4))
  }

  @inlinable public static func buildBlock<
    C0: View, C1: View, C2: View, C3: View, C4: View, C5: View
  >(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5
  ) -> TupleView<(C0, C1, C2, C3, C4, C5)> {
    TupleView((c0, c1, c2, c3, c4, c5))
  }

  @inlinable public static func buildBlock<
    C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View
  >(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6))
  }

  @inlinable public static func buildBlock<
    C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View, C7: View
  >(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6, _ c7: C7
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6, C7)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6, c7))
  }

  @inlinable public static func buildBlock<
    C0: View, C1: View, C2: View, C3: View, C4: View, C5: View, C6: View, C7: View, C8: View
  >(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6, _ c7: C7, _ c8: C8
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6, C7, C8)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6, c7, c8))
  }

  @inlinable public static func buildBlock<
    C0: View, C1: View, C2: View, C3: View, C4: View,
    C5: View, C6: View, C7: View, C8: View, C9: View
  >(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4,
    _ c5: C5, _ c6: C6, _ c7: C7, _ c8: C8, _ c9: C9
  ) -> TupleView<(C0, C1, C2, C3, C4, C5, C6, C7, C8, C9)> {
    TupleView((c0, c1, c2, c3, c4, c5, c6, c7, c8, c9))
  }

  @inlinable public static func buildExpression<Content: View>(_ content: Content) -> Content {
    content
  }

  @inlinable public static func buildOptional<Content: View>(
    _ component: Content?
  ) -> _ConditionalContent<Content, EmptyView> {
    if let content = component {
      return _ConditionalContent(storage: .trueContent(content))
    }
    return _ConditionalContent(storage: .falseContent(EmptyView()))
  }

  @inlinable public static func buildEither<TrueContent: View, FalseContent: View>(
    first component: TrueContent
  ) -> _ConditionalContent<TrueContent, FalseContent> {
    _ConditionalContent(storage: .trueContent(component))
  }

  @inlinable public static func buildEither<TrueContent: View, FalseContent: View>(
    second component: FalseContent
  ) -> _ConditionalContent<TrueContent, FalseContent> {
    _ConditionalContent(storage: .falseContent(component))
  }
}

@resultBuilder
public enum SceneBuilder {
  @inlinable public static func buildBlock<Content: Scene>(_ content: Content) -> Content {
    content
  }
  @inlinable public static func buildExpression<Content: Scene>(_ content: Content) -> Content {
    content
  }
}

// MARK: - Core Protocols

public protocol View {
  associatedtype Body: View
  var body: Self.Body { get }
}

public protocol Scene {
  associatedtype Body: Scene
  var body: Self.Body { get }
}

public protocol App {
  associatedtype Body: Scene
  var body: Self.Body { get }
  init()
}

extension App {
  public static func main() { fatalError() }
}

public protocol ShapeStyle {}

public protocol Shape: View {}

// MARK: - Structural Views & Scenes

// Device ABI: 0 bytes, init() is bare `ret`.
@frozen public struct EmptyView: View {
  @inlinable public init() {}
  public var body: EmptyView { fatalError() }
}

// Device ABI: @frozen generic wrapper around Swift tuple metadata.
@frozen public struct TupleView<T>: View {
  public var value: T
  @inlinable public init(_ value: T) { self.value = value }
  public var body: some View { EmptyView() }
}

// Device ABI (SwiftUICore): @frozen { let storage: Storage } with Storage
// cases trueContent(A) / falseContent(B); View conformance exported conditionally.
@frozen public struct _ConditionalContent<TrueContent, FalseContent> {
  @frozen public enum Storage {
    case trueContent(TrueContent)
    case falseContent(FalseContent)
  }
  public let storage: Storage
  @inlinable public init(storage: Storage) { self.storage = storage }
}

extension _ConditionalContent: View where TrueContent: View, FalseContent: View {
  public var body: some View { EmptyView() }
}

public struct EmptyScene: Scene {
  public init() { fatalError() }
  public var body: some Scene { EmptyScene() }
}

public struct WindowGroup<Content: View>: Scene {
  public init(@ViewBuilder content: () -> Content) { fatalError() }
  public var body: some Scene { EmptyScene() }
}

// MARK: - Alignment & Geometry Value Types (iOS 27.2 ABI-Verified)

// Device ABI: HorizontalAlignment { key: AlignmentKey { bits: UInt } } — 8 bytes in x0.
@frozen public struct HorizontalAlignment {
  public var key: UInt
  public static var center: HorizontalAlignment { fatalError() }
  public static var leading: HorizontalAlignment { fatalError() }
  public static var trailing: HorizontalAlignment { fatalError() }
}

// Device ABI: VerticalAlignment { key: AlignmentKey { bits: UInt } } — 8 bytes in x0.
// Verified via HStack.init (`stp x0, x1, [x29, #-0x18]`).
@frozen public struct VerticalAlignment {
  public var key: UInt
  public static var top: VerticalAlignment { fatalError() }
  public static var center: VerticalAlignment { fatalError() }
  public static var bottom: VerticalAlignment { fatalError() }
  public static var firstTextBaseline: VerticalAlignment { fatalError() }
  public static var lastTextBaseline: VerticalAlignment { fatalError() }
}

// Device ABI: Alignment { horizontal: HorizontalAlignment, vertical: VerticalAlignment } —
// 16 bytes passed in two registers (x0, x1). Verified via ZStack.init & View.frame.
@frozen public struct Alignment {
  public var horizontal: HorizontalAlignment
  public var vertical: VerticalAlignment
  public init(horizontal: HorizontalAlignment, vertical: VerticalAlignment) { fatalError() }
  public static var center: Alignment { fatalError() }
  public static var leading: Alignment { fatalError() }
  public static var trailing: Alignment { fatalError() }
  public static var top: Alignment { fatalError() }
  public static var bottom: Alignment { fatalError() }
  public static var topLeading: Alignment { fatalError() }
  public static var topTrailing: Alignment { fatalError() }
  public static var bottomLeading: Alignment { fatalError() }
  public static var bottomTrailing: Alignment { fatalError() }
}

// Device ABI: Edge is @frozen Int8 enum; Edge.Set is @frozen OptionSet { rawValue: Int8 }
// returned/passed in w0 (`mov w0, #0xf; ret` for Edge.Set.all).
@frozen public enum Edge: Int8 {
  case top = 0
  case leading = 1
  case bottom = 2
  case trailing = 3

  @frozen public struct Set: OptionSet {
    public let rawValue: Int8
    @inlinable public init(rawValue: Int8) { self.rawValue = rawValue }
    public static var top: Edge.Set { fatalError() }
    public static var leading: Edge.Set { fatalError() }
    public static var bottom: Edge.Set { fatalError() }
    public static var trailing: Edge.Set { fatalError() }
    public static var all: Edge.Set { fatalError() }
    public static var horizontal: Edge.Set { fatalError() }
    public static var vertical: Edge.Set { fatalError() }
  }
}

// Device ABI: EdgeInsets { top, leading, bottom, trailing: CGFloat } — 32 bytes in d0..d3.
// Verified via View.padding(EdgeInsets) (`stp d0, d1, [sp, #0x8]; stp d2, d3, [sp, #0x18]`).
@frozen public struct EdgeInsets {
  public var top: CGFloat
  public var leading: CGFloat
  public var bottom: CGFloat
  public var trailing: CGFloat
  public init(top: CGFloat, leading: CGFloat, bottom: CGFloat, trailing: CGFloat) { fatalError() }
  @inlinable public init() {
    self.top = 0
    self.leading = 0
    self.bottom = 0
    self.trailing = 0
  }
}

// Device ABI: Axis is @frozen Int8 enum; Axis.Set is @frozen OptionSet { rawValue: Int8 }
// returned/passed in w0 (`mov w0, #0x2; ret` for Axis.Set.vertical).
@frozen public enum Axis: Int8 {
  case horizontal = 0
  case vertical = 1

  @frozen public struct Set: OptionSet {
    public let rawValue: Int8
    @inlinable public init(rawValue: Int8) { self.rawValue = rawValue }
    public static var horizontal: Axis.Set { fatalError() }
    public static var vertical: Axis.Set { fatalError() }
  }
}

// Device ABI: UnitPoint { x: CGFloat, y: CGFloat } — 16 bytes in d0, d1.
// Verified via UnitPoint.topLeading (`movi.2d v0, #0; movi.2d v1, #0; ret`).
@frozen public struct UnitPoint {
  public var x: CGFloat
  public var y: CGFloat
  public init(x: CGFloat, y: CGFloat) { fatalError() }
  public static var zero: UnitPoint { fatalError() }
  public static var center: UnitPoint { fatalError() }
  public static var leading: UnitPoint { fatalError() }
  public static var trailing: UnitPoint { fatalError() }
  public static var top: UnitPoint { fatalError() }
  public static var bottom: UnitPoint { fatalError() }
  public static var topLeading: UnitPoint { fatalError() }
  public static var topTrailing: UnitPoint { fatalError() }
  public static var bottomLeading: UnitPoint { fatalError() }
  public static var bottomTrailing: UnitPoint { fatalError() }
}

// Device ABI: SafeAreaRegions { rawValue: UInt } — 8 bytes in x0.
// Verified via SafeAreaRegions.all (`mov x0, #-1; ret`).
@frozen public struct SafeAreaRegions: OptionSet {
  public let rawValue: UInt
  @inlinable public init(rawValue: UInt) { self.rawValue = rawValue }
  public static var all: SafeAreaRegions { fatalError() }
  public static var container: SafeAreaRegions { fatalError() }
  public static var keyboard: SafeAreaRegions { fatalError() }
}

// Device ABI: FillStyle { isEOFilled: Bool, isAntialiased: Bool } — 2 bytes packed in x0.
// Verified via FillStyle.init(eoFill:antialiased:).
@frozen public struct FillStyle {
  public var isEOFilled: Bool
  public var isAntialiased: Bool
  @inlinable public init(eoFill: Bool = false, antialiased: Bool = true) {
    self.isEOFilled = eoFill
    self.isAntialiased = antialiased
  }
}

// Device ABI: TextAlignment is @frozen 1-byte enum passed in w0.
// Verified via View.multilineTextAlignment (`strb w22, [sp, #0xf]`).
@frozen public enum TextAlignment {
  case leading
  case center
  case trailing
}

// Device ABI: RoundedCornerStyle is RESILIENT (non-@frozen)!
// Verified via Capsule.init(style:) & RoundedRectangle.init(cornerRadius:style:)
// which both dereference pointer x0 (`ldrb w9, [x0]`).
public enum RoundedCornerStyle {
  case circular
  case continuous
}

// MARK: - Layout Containers

public struct VStack<Content: View>: View {
  public init(
    alignment: HorizontalAlignment = .center,
    spacing: CGFloat? = nil,
    @ViewBuilder content: () -> Content
  ) { fatalError() }
  public var body: some View { EmptyView() }
}

public struct HStack<Content: View>: View {
  public init(
    alignment: VerticalAlignment = .center,
    spacing: CGFloat? = nil,
    @ViewBuilder content: () -> Content
  ) { fatalError() }
  public var body: some View { EmptyView() }
}

public struct ZStack<Content: View>: View {
  public init(
    alignment: Alignment = .center,
    @ViewBuilder content: () -> Content
  ) { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: Spacer { var minLength: CGFloat? } is @frozen (Spacer.init is bare `ret`).
@frozen public struct Spacer: View {
  public var minLength: CGFloat?
  public init(minLength: CGFloat? = nil) { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: Divider {} is 0 bytes (`Divider.init()` is bare `ret`).
@frozen public struct Divider: View {
  public init() { fatalError() }
  public var body: some View { EmptyView() }
}

public struct ScrollView<Content: View>: View {
  public init(
    _ axes: Axis.Set = .vertical,
    showsIndicators: Bool = true,
    @ViewBuilder content: () -> Content
  ) { fatalError() }
  public var body: some View { EmptyView() }
}

public struct NavigationPath {
  public init() { fatalError() }
}

public struct NavigationStack<Data, Root: View>: View {
  public init(@ViewBuilder root: () -> Root) where Data == NavigationPath { fatalError() }
  public init(path: Binding<NavigationPath>, @ViewBuilder root: () -> Root) where Data == NavigationPath {
    fatalError()
  }
  public var body: some View { EmptyView() }
}

// Device ABI: Section<Parent, Content, Footer> is unconstrained at the struct level;
// View conformance is conditional on all three generic parameters conforming to View.
public struct Section<Parent, Content, Footer> {
  public init() { fatalError() }
}

extension Section: View where Parent: View, Content: View, Footer: View {
  public var body: some View { EmptyView() }
}

extension Section where Parent == EmptyView, Content: View, Footer == EmptyView {
  public init(@ViewBuilder content: () -> Content) { fatalError() }
}

extension Section where Parent == Text, Content: View, Footer == EmptyView {
  public init<S: StringProtocol>(_ title: S, @ViewBuilder content: () -> Content) { fatalError() }
  public init(_ titleKey: LocalizedStringKey, @ViewBuilder content: () -> Content) { fatalError() }
}

extension Section where Parent: View, Content: View, Footer == EmptyView {
  public init(header: Parent, @ViewBuilder content: () -> Content) { fatalError() }
}

extension Section where Parent: View, Content: View, Footer: View {
  public init(header: Parent, footer: Footer, @ViewBuilder content: () -> Content) { fatalError() }
}

// Device ABI: List has two unconstrained generic params (Selection, Content);
// plain List { } lives in `extension List where Selection == Never`.
public struct List<Selection, Content>: View {
  public init() {}
  public var body: some View { EmptyView() }
}

extension List where Selection == Never {
  public init(@ViewBuilder content: () -> Content) { fatalError() }
}

public struct ForEach<Data, ID, Content> {
  public init() {}
}

extension ForEach: View where Content: View {
  public var body: some View { EmptyView() }
}

extension ForEach where Data == Range<Int>, ID == Int, Content: View {
  public init(_ data: Range<Int>, @ViewBuilder content: @escaping (Int) -> Content) { fatalError() }
}

public struct NavigationLink<Label: View, Destination: View>: View {
  public init(destination: Destination, @ViewBuilder label: () -> Label) { fatalError() }
  public var body: some View { EmptyView() }
}

// MARK: - Text, Image & LocalizedStringKey

// Device ABI (iOS 27.2 SwiftUICore):
// Text is @frozen, 0x20 bytes, returned in x0..x3 (payload words, tag byte, modifiers).
@frozen public struct Text: View {
  @frozen public enum Storage {
    case string(String)
    case deviceStorage(UInt64, UInt64)
  }
  public struct Modifier {}
  public var storage: Storage
  public var modifiers: [Modifier]
  public init<S: StringProtocol>(_ content: S) { fatalError() }
  public init(verbatim content: String) { fatalError() }
  public func bold() -> Text { fatalError() }
  public func italic() -> Text { fatalError() }
  public func font(_ font: Font?) -> Text { fatalError() }
  public func fontWeight(_ weight: Font.Weight?) -> Text { fatalError() }
  public func foregroundColor(_ color: Color?) -> Text { fatalError() }
  public func foregroundStyle<S: ShapeStyle>(_ style: S) -> Text { fatalError() }
  public func kerning(_ kerning: CGFloat) -> Text { fatalError() }
  public func tracking(_ tracking: CGFloat) -> Text { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: Image { provider: AnyImageProviderBox } — 1 word in x0.
@frozen public struct Image: View {
  public var provider: AnyObject
  public init(systemName: String) { fatalError() }
  public var body: some View { EmptyView() }
}

public struct LocalizedStringKey {
  public init(_ value: String) { fatalError() }
}

// MARK: - State & Binding (iOS 27.2 ABI-Verified)

// Device ABI: Transaction { plist: PropertyList { elements: Element? } } — 1 optional class ref.
@frozen public struct Transaction {
  public var plist: AnyObject?
}

// Device ABI: State { _value: Value, _location: AnyLocation<Value>? } — 2 words.
@propertyWrapper
@frozen public struct State<Value> {
  public var _value: Value
  public var _location: AnyObject?
  public init(wrappedValue: Value) { fatalError() }
  public var wrappedValue: Value {
    get { fatalError() }
    nonmutating set { fatalError() }
  }
  public var projectedValue: Binding<Value> { fatalError() }
}

// Device ABI (iOS 27.2 SwiftUICore & Toggle.init disassembly):
// Binding<Value> is @frozen { transaction: Transaction, location: AnyLocation<Value>, _value: Value }.
// Concrete Binding<Bool> is passed in 3 registers (x0=transaction, x1=location, x2=_value)
// to Toggle.init(isOn:label:) and Toggle.init(_:isOn:).
@propertyWrapper
@frozen public struct Binding<Value> {
  public var transaction: Transaction
  public var location: AnyObject
  public var _value: Value
  public init(get: @escaping () -> Value, set: @escaping (Value) -> Void) { fatalError() }
  public var wrappedValue: Value {
    get { fatalError() }
    nonmutating set { fatalError() }
  }
  public var projectedValue: Binding<Value> { fatalError() }
}

// MARK: - Controls

public struct Button<Label: View>: View {
  public init(action: @escaping () -> Void, @ViewBuilder label: () -> Label) { fatalError() }
  public var body: some View { EmptyView() }
}

extension Button where Label == Text {
  public init<S: StringProtocol>(_ title: S, action: @escaping () -> Void) { fatalError() }
}

public struct Toggle<Label: View>: View {
  public init(isOn: Binding<Bool>, @ViewBuilder label: () -> Label) { fatalError() }
  public var body: some View { EmptyView() }
}

extension Toggle where Label == Text {
  public init<S: StringProtocol>(_ title: S, isOn: Binding<Bool>) { fatalError() }
  public init(_ titleKey: LocalizedStringKey, isOn: Binding<Bool>) { fatalError() }
}

public struct ProgressView<Label: View, CurrentValueLabel: View>: View {
  public init(
    @ViewBuilder label: () -> Label,
    @ViewBuilder currentValueLabel: () -> CurrentValueLabel
  ) { fatalError() }
  public init<V: BinaryFloatingPoint>(
    value: V?,
    total: V = 1.0
  ) where Label == EmptyView, CurrentValueLabel == EmptyView { fatalError() }
  public init<V: BinaryFloatingPoint>(
    value: V?,
    total: V = 1.0,
    @ViewBuilder label: () -> Label
  ) where CurrentValueLabel == EmptyView { fatalError() }
  public var body: some View { EmptyView() }
}

extension ProgressView where CurrentValueLabel == EmptyView {
  public init() where Label == EmptyView { fatalError() }
  public init(@ViewBuilder label: () -> Label) { fatalError() }
  public init<S: StringProtocol>(_ title: S) where Label == Text { fatalError() }
}

// MARK: - Shapes (iOS 27.2 ABI-Verified)

// Device ABI: Circle {} is 0 bytes (`Circle.init()` is bare `ret`).
@frozen public struct Circle: Shape, View {
  public init() { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: Rectangle {} is 0 bytes (`Rectangle.init()` is bare `ret`).
@frozen public struct Rectangle: Shape, View {
  public init() { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: Capsule is RESILIENT (non-@frozen); Capsule.init(style:) writes [x8].
public struct Capsule: Shape, View {
  public init(style: RoundedCornerStyle = .circular) { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: RoundedRectangle is RESILIENT (non-@frozen); init writes [x8] (24 bytes).
public struct RoundedRectangle: Shape, View {
  public init(cornerRadius: CGFloat, style: RoundedCornerStyle = .circular) { fatalError() }
  public init(cornerSize: CGSize, style: RoundedCornerStyle = .circular) { fatalError() }
  public var body: some View { EmptyView() }
}

extension Shape {
  public func fill<S: ShapeStyle>(_ content: S, style: FillStyle = FillStyle()) -> some View {
    EmptyView()
  }
  public func stroke<S: ShapeStyle>(_ content: S, lineWidth: CGFloat = 1) -> some View {
    EmptyView()
  }
  public func stroke(lineWidth: CGFloat = 1) -> some View {
    EmptyView()
  }
}

// MARK: - Colors, Gradients & Fonts

// Device ABI: Color { provider: AnyColorBox } — 1 word in x0.
// Color conforms to both ShapeStyle and View on iOS 27.2.
@frozen public struct Color: ShapeStyle, View {
  // Device ABI: RGBColorSpace is RESILIENT (`Color.init` executes `ldrb w8, [x0]`).
  public enum RGBColorSpace {
    case sRGB
    case sRGBLinear
    case displayP3
  }

  public var provider: AnyObject

  public static var red: Color { fatalError() }
  public static var green: Color { fatalError() }
  public static var blue: Color { fatalError() }
  public static var orange: Color { fatalError() }
  public static var gray: Color { fatalError() }
  public static var primary: Color { fatalError() }
  public static var secondary: Color { fatalError() }
  public static var white: Color { fatalError() }
  public static var black: Color { fatalError() }
  public static var purple: Color { fatalError() }
  public static var pink: Color { fatalError() }
  public static var yellow: Color { fatalError() }
  public static var cyan: Color { fatalError() }
  public static var indigo: Color { fatalError() }
  public static var mint: Color { fatalError() }
  public static var teal: Color { fatalError() }
  public static var brown: Color { fatalError() }
  public static var clear: Color { fatalError() }
  public static var accentColor: Color { fatalError() }

  public init(
    _ colorSpace: RGBColorSpace = .sRGB,
    red: Double,
    green: Double,
    blue: Double,
    opacity: Double = 1
  ) { fatalError() }

  public init(
    _ colorSpace: RGBColorSpace = .sRGB,
    white: Double,
    opacity: Double = 1
  ) { fatalError() }

  public init(
    hue: Double,
    saturation: Double,
    brightness: Double,
    opacity: Double = 1
  ) { fatalError() }

  public func opacity(_ opacity: Double) -> Color { fatalError() }
  public var body: some View { EmptyView() }
}

// Device ABI: Gradient { stops: [Stop] } — 1 word in x0 (verified via LinearGradient.init `str x0, [x8]`).
@frozen public struct Gradient {
  @frozen public struct Stop {
    public var color: Color
    public var location: CGFloat
    @inlinable public init(color: Color, location: CGFloat) {
      self.color = color
      self.location = location
    }
  }
  public var stops: [Stop]
  public init(colors: [Color]) { fatalError() }
  public init(stops: [Stop]) { fatalError() }
}

// Device ABI: LinearGradient { gradient, startPoint, endPoint } — 40 bytes, returned in [x8].
@frozen public struct LinearGradient: ShapeStyle, View {
  public var gradient: Gradient
  public var startPoint: UnitPoint
  public var endPoint: UnitPoint
  public init(gradient: Gradient, startPoint: UnitPoint, endPoint: UnitPoint) { fatalError() }
  @inlinable public init(colors: [Color], startPoint: UnitPoint, endPoint: UnitPoint) {
    self.init(gradient: Gradient(colors: colors), startPoint: startPoint, endPoint: endPoint)
  }
  public var body: some View { EmptyView() }
}

// Device ABI: Font { provider: AnyFontBox } — 1 word in x0.
// Font.Weight is @frozen { value: CGFloat } (d0); Font.Design is RESILIENT (`ldrb w19, [x0]`).
@frozen public struct Font {
  @frozen public struct Weight {
    public var value: CGFloat
    public static var ultraLight: Font.Weight { fatalError() }
    public static var thin: Font.Weight { fatalError() }
    public static var light: Font.Weight { fatalError() }
    public static var regular: Font.Weight { fatalError() }
    public static var medium: Font.Weight { fatalError() }
    public static var semibold: Font.Weight { fatalError() }
    public static var bold: Font.Weight { fatalError() }
    public static var heavy: Font.Weight { fatalError() }
    public static var black: Font.Weight { fatalError() }
  }

  public enum Design {
    case `default`
    case serif
    case rounded
    case monospaced
  }

  public var provider: AnyObject

  public static var largeTitle: Font { fatalError() }
  public static var title: Font { fatalError() }
  public static var title2: Font { fatalError() }
  public static var title3: Font { fatalError() }
  public static var headline: Font { fatalError() }
  public static var subheadline: Font { fatalError() }
  public static var body: Font { fatalError() }
  public static var callout: Font { fatalError() }
  public static var caption: Font { fatalError() }
  public static var caption2: Font { fatalError() }
  public static var footnote: Font { fatalError() }

  public static func system(
    size: CGFloat,
    weight: Font.Weight = .regular,
    design: Font.Design = .default
  ) -> Font { fatalError() }

  public func bold() -> Font { fatalError() }
  public func italic() -> Font { fatalError() }
  public func weight(_ weight: Font.Weight) -> Font { fatalError() }
  public func monospaced() -> Font { fatalError() }
  public func monospacedDigit() -> Font { fatalError() }
}

// MARK: - View Modifiers (All Verified Against iOS 27.2 SwiftUI/SwiftUICore Exports)

extension View {
  public func padding(_ length: CGFloat) -> some View { EmptyView() }
  public func padding(_ edges: Edge.Set = .all, _ length: CGFloat? = nil) -> some View { EmptyView() }
  public func padding(_ insets: EdgeInsets) -> some View { EmptyView() }

  @_disfavoredOverload public func font(_ font: Font?) -> some View { EmptyView() }
  @_disfavoredOverload public func fontWeight(_ weight: Font.Weight?) -> some View { EmptyView() }
  @_disfavoredOverload public func bold(_ isActive: Bool = true) -> some View { EmptyView() }
  @_disfavoredOverload public func italic(_ isActive: Bool = true) -> some View { EmptyView() }

  @_disfavoredOverload public func foregroundColor(_ color: Color?) -> some View { EmptyView() }
  @_disfavoredOverload public func foregroundStyle<S: ShapeStyle>(_ style: S) -> some View { EmptyView() }
  public func tint(_ tint: Color?) -> some View { EmptyView() }
  public func opacity(_ opacity: Double) -> some View { EmptyView() }

  public func cornerRadius(_ radius: CGFloat, antialiased: Bool = true) -> some View { EmptyView() }
  public func clipShape<S: Shape>(_ shape: S, style: FillStyle = FillStyle()) -> some View { EmptyView() }

  public func frame(
    width: CGFloat? = nil,
    height: CGFloat? = nil,
    alignment: Alignment = .center
  ) -> some View { EmptyView() }

  public func frame(
    minWidth: CGFloat? = nil,
    idealWidth: CGFloat? = nil,
    maxWidth: CGFloat? = nil,
    minHeight: CGFloat? = nil,
    idealHeight: CGFloat? = nil,
    maxHeight: CGFloat? = nil,
    alignment: Alignment = .center
  ) -> some View { EmptyView() }

  public func background<S: ShapeStyle>(
    _ style: S,
    ignoresSafeAreaEdges edges: Edge.Set = .all
  ) -> some View { EmptyView() }

  public func background<S: ShapeStyle, T: Shape>(
    _ style: S,
    in shape: T,
    fillStyle: FillStyle = FillStyle()
  ) -> some View { EmptyView() }

  @_disfavoredOverload public func background<Background: View>(
    _ background: Background,
    alignment: Alignment = .center
  ) -> some View { EmptyView() }

  public func overlay<Overlay: View>(
    _ overlay: Overlay,
    alignment: Alignment = .center
  ) -> some View { EmptyView() }

  public func overlay<S: ShapeStyle, T: Shape>(
    _ style: S,
    in shape: T,
    fillStyle: FillStyle = FillStyle()
  ) -> some View { EmptyView() }

  public func shadow(
    color: Color = Color(.sRGBLinear, white: 0, opacity: 0.33),
    radius: CGFloat,
    x: CGFloat = 0,
    y: CGFloat = 0
  ) -> some View { EmptyView() }

  public func multilineTextAlignment(_ alignment: TextAlignment) -> some View { EmptyView() }
  public func disabled(_ disabled: Bool) -> some View { EmptyView() }

  public func ignoresSafeArea(
    _ regions: SafeAreaRegions = .all,
    edges: Edge.Set = .all
  ) -> some View { EmptyView() }

  public func navigationTitle(_ title: LocalizedStringKey) -> some View { EmptyView() }
  public func navigationTitle<S: StringProtocol>(_ title: S) -> some View { EmptyView() }
}
