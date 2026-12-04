function test_replay()
    % TEST_REPLAY Compare every native result through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_DIMENSIONAL_RESULTS');
    assert(~isempty(path), 'RICEMATH_DIMENSIONAL_RESULTS must name the native results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    differences = {};
    seen = {};
    for line = 1:numel(lines) - 1
        row = strsplit(lines{line}, '\t');
        if strcmp(row{1}, 'U')
            continue
        end
        assert(any(strcmp(row{1}, {'R', 'B'})), 'Expected a result line');
        count = count + strcmp(row{1}, 'R');
        seen{end + 1} = row{3};
        try
            args = decode_hex(row{5});
            [inputs, width] = arguments_for(row{3}, args, row{2});
            call = str2func(['ricemath.dimensional.' row{3}]);
            [value, err] = call(inputs{:});
            status = 0;
            field = '-';
            if ~isempty(err)
                status = err.status;
                if ~isempty(err.field)
                    field = err.field;
                end
            end
            assert(status, c_status(row{3}, str2double(row{7})));
            assert(field, row{8});
            actual = result_values(row{3}, value, width);
            expected = decode_hex(row{6});
            assert(typecast(double(actual(:)), 'uint64'), typecast(expected(:), 'uint64'));
        catch fault
            differences{end + 1} = sprintf('%d %s (%s): %s', ...
                                           line, row{3}, row{4}, fault.message);
        end
    end
    fprintf('MATLAB replay: %d rows, %d functions, %d differences\n', ...
            count, numel(unique(seen)), numel(differences));
    fprintf('%s\n', differences{1:min(10, numel(differences))});
    assert(strcmp(lines{end}, sprintf('END %d', count)), 'END count mismatch');
    names = ricemath_dimensional_mex('functions');
    assert(isempty(setdiff(names, [seen {'version'}])), 'Missing bound function');
    assert(isempty(differences), 'Fixture replay differs');
end

function values = decode_hex(text)
    % DECODE_HEX Keep all 64 bits; a dash is an empty list.
    values = [];
    if ~strcmp(text, '-')
        words = char(strsplit(text, ','));
        bits = bitor(bitshift(uint64(hex2dec(words(:, 1:8))), 32), ...
                     uint64(hex2dec(words(:, 9:16))));
        values = typecast(bits, 'double');
    end
end

function dims = dimensions(values)
    % DIMENSIONS Read consecutive seven-exponent columns.
    dims = struct('exponents', cell(1, numel(values) / 7));
    for index = 1:numel(dims)
        dims(index).exponents = int32(values(7 * index - 6:7 * index));
    end
end

function group = rationals(values)
    % RATIONALS Read consecutive numerator/denominator pairs.
    group = struct('num', cell(1, numel(values) / 2), 'den', cell(1, numel(values) / 2));
    for index = 1:numel(group)
        group(index).num = int64(values(2 * index - 1));
        group(index).den = int64(values(2 * index));
    end
end

function [inputs, width] = arguments_for(name, args, precision)
    % ARGUMENTS_FOR Translate the flat native protocol to typed public arguments.
    width = 0;
    switch name
        case {'rank', 'echelon_form', 'nullspace_basis', 'default_repeating'}
            width = numel(args) / 7;
            inputs = {dimensions(args)};
        case {'product_dimension', 'pi_groups', 'repeating_by_preference', 'is_repeating_set'}
            width = args(1);
            inputs = {dimensions(args(2:7 * width + 1))};
            tail = args(7 * width + 2:end);
            if strcmp(name, 'product_dimension')
                inputs{2} = int64(tail);
            else
                inputs{2} = uint64(tail);
            end
        case {'pi_value', 'prototype_value'}
            width = args(1);
            inputs = {rationals(args(2:2 * width + 1)), args(2 * width + 2:end)};
            if strcmp(name, 'prototype_value')
                tail = inputs{2};
                inputs(2:4) = {tail(1:width), tail(width + 1:2 * width), uint64(tail(end))};
            end
            if strcmp(precision, 'f32')
                inputs{2} = single(inputs{2});
            end
        case {'parse_dimension', 'find'}
            inputs = {''};
            if ~isempty(args)
                inputs = {native2unicode(uint8(args), 'UTF-8')};
            end
        case 'format_dimension'
            inputs = {dimensions(args(1:7)), uint64(args(8) + 1)};
        otherwise
            if strncmp(name, 'dimension_', 10) || strncmp(name, 'rational_', 9) || ...
                    strcmp(name, 'catalog')
                inputs = exact_arguments(name, args);
                return
            end
            if strcmp(precision, 'f32')
                args = single(args);
            end
            inputs = num2cell(args);
    end
end

function values = result_values(name, value, width)
    % RESULT_VALUES Flatten the C result in the native protocol's order.
    values = value;
    if isempty(value)
        values = [];
    elseif strcmp(name, 'catalog')
        values = catalog_count();
    elseif strcmp(name, 'find')
        values = 0;
        while true
            entry = ricemath.dimensional.catalog(uint64(values));
            if strcmp(entry.symbol, value.symbol)
                break
            end
            values = values + 1;
        end
    elseif strcmp(name, 'echelon_form')
        values = [double(value.rank) double(value.variables)];
    elseif isstruct(value) && isfield(value, 'exponents')
        values = double(value.exponents);
    elseif isstruct(value) && isfield(value, 'num')
        if strcmp(name, 'pi_groups')
            value = reshape(value, 16, []);
            value = value(1:width, :);
        end
        values = reshape([double([value.num]); double([value.den])], 1, []);
    elseif strcmp(name, 'nullspace_basis')
        values = reshape(value, 16, []);
        values = reshape(values(1:width, :), 1, []);
    elseif ischar(value)
        values = double(unicode2native(value(:)', 'UTF-8'));
    end
end

%!test
%! test_replay();

%!test
%! previous = getenv('RICEMATH_DIMENSIONAL_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_DIMENSIONAL_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_DIMENSIONAL_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_DIMENSIONAL_RESULTS', previous);
%! end_unwind_protect

function count = catalog_count()
    % CATALOG_COUNT Traverse the indexed C catalog until the first invalid index.
    count = 0;
    while true
        [~, err] = ricemath.dimensional.catalog(uint64(count));
        if ~isempty(err)
            return
        end
        count = count + 1;
    end
end

function status = c_status(name, status)
    % C_STATUS Account for C slice lengths in parameter positions.
    position = floor(status / 256);
    if position > 0
        if strcmp(name, 'prototype_value')
            position = 2 * position - 1;
        elseif any(strcmp(name, {'product_dimension', 'nullspace_basis', ...
                                 'default_repeating', 'repeating_by_preference', ...
                                 'is_repeating_set', 'pi_groups', 'pi_value'}))
            position = 2 * position - 1;
        end
        status = mod(status, 256) + 256 * position;
    end
end

function inputs = exact_arguments(name, args)
    % EXACT_ARGUMENTS Preserve exact scalar argument types.
    switch name
        case {'dimension_product', 'dimension_quotient'}
            inputs = {dimensions(args(1:7)), dimensions(args(8:14))};
        case 'dimension_power'
            inputs = {dimensions(args(1:7)), int32(args(8))};
        case 'catalog'
            inputs = {uint64(0)};
        case 'rational_new'
            inputs = {int64(args(1)), int64(args(2))};
        case 'rational_checked_neg'
            inputs = {rationals(args)};
        case {'rational_checked_add', 'rational_checked_sub', ...
              'rational_checked_mul', 'rational_checked_div'}
            inputs = {rationals(args(1:2)), rationals(args(3:4))};
    end
end
