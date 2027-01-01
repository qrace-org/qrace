// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

#pragma once

#include <optional>

#include <qrace/generated/qrace/api.hpp>
#include <qrace/whole_number.hpp>

namespace qrace {

/// The page a drawing is made for: `Theme::light`, dark lines on white, or `Theme::dark`, light lines on
/// near black.
using Theme = generated::Theme;

/// How a circuit is drawn as text.
struct DrawOptions {
    /// The most characters a line has, or -1 for lines as long as the circuit: 80 if left out.
    std::optional<WholeNumber> fold{};
};

/// How a circuit is drawn as SVG.
struct SvgOptions {
    /// The most columns of the circuit a row has, or -1 for one row: 25 if left out.
    std::optional<WholeNumber> fold{};
    /// How many times its own size the drawing is shown at.
    double scale = 1;
    Theme theme = Theme::light;
    /// The most units a row is wide, before the drawing is scaled: as wide as its columns if left out.
    std::optional<double> width{};
};

/// How a circuit is drawn as LaTeX.
struct LatexOptions {
    /// The most columns of the circuit a row has, or -1 for one row: 25 if left out.
    std::optional<WholeNumber> fold{};
};

/// How counts are drawn.
struct HistogramOptions {
    /// How many times its own size the chart is shown at.
    double scale = 1;
    Theme theme = Theme::light;
    /// Whether a bar is as high as the part of the shots that had its key, and not as their count.
    bool should_show_probabilities = false;
};

namespace detail {

/// Copies the options of a text into the library.
inline generated::DrawOptions write_options(const DrawOptions& options) {
    generated::DrawOptions handle = generated::draw_options_new();
    if (options.fold) {
        generated::draw_options_set_fold(handle, options.fold->get_int32("fold"));
    }
    return handle;
}

/// Copies the options of an SVG into the library.
inline generated::SvgOptions write_options(const SvgOptions& options) {
    generated::SvgOptions handle = generated::svg_options_new();
    if (options.fold) {
        generated::svg_options_set_fold(handle, options.fold->get_int32("fold"));
    }
    generated::svg_options_set_scale(handle, options.scale);
    generated::svg_options_set_theme(handle, options.theme);
    if (options.width) {
        generated::svg_options_set_width(handle, *options.width);
    }
    return handle;
}

/// Copies the options of a LaTeX file into the library.
inline generated::LatexOptions write_options(const LatexOptions& options) {
    generated::LatexOptions handle = generated::latex_options_new();
    if (options.fold) {
        generated::latex_options_set_fold(handle, options.fold->get_int32("fold"));
    }
    return handle;
}

/// Copies the options of a chart into the library.
inline generated::HistogramOptions write_options(const HistogramOptions& options) {
    generated::HistogramOptions handle = generated::histogram_options_new();
    generated::histogram_options_set_scale(handle, options.scale);
    generated::histogram_options_set_theme(handle, options.theme);
    generated::histogram_options_set_should_show_probabilities(handle, options.should_show_probabilities);
    return handle;
}

}  // namespace detail

}  // namespace qrace
