function [out, err] = ricemath_dimensional_call(name, varargin)
    % RICEMATH_DIMENSIONAL_CALL Broadcast real arrays and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(name, {'pi_value', 'prototype_value'}))
        [out, err] = slice_call(name, varargin);
        err = finish_error(err, nargout);
        return
    end
    if is_passthrough(name, varargin)
        [out, err] = ricemath_dimensional_mex(name, varargin{:});
        err = finish_error(err, nargout);
        return
    end
    use_single = any(cellfun(@(value) isa(value, 'single'), varargin));
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            if isstruct(value) && is_measured(name)
                [out, err] = ricemath_dimensional_mex([name '_u'], varargin{:});
                err = finish_error(err, nargout);
                return
            end
            error('ricemath:dimensional:invalid_input', 'Expected full real numeric inputs');
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch fault
            error('ricemath:dimensional:invalid_input', '%s', fault.message);
        end
    end
    for index = 1:numel(varargin)
        value = bsxfun(@plus, varargin{index}, zeros(size(shape)));
        if use_single
            varargin{index} = single(value);
        else
            varargin{index} = double(value);
        end
    end
    if use_single
        name = [name '_f32'];
    end
    [out, err] = ricemath_dimensional_mex(name, varargin{:});
    err = finish_error(err, nargout);
end

function found = is_passthrough(name, args)
    % IS_PASSTHROUGH True when the call goes to the gateway without broadcasting.
    found = isempty(args) || (isstruct(args{1}) && ~is_measured(name)) || ischar(args{1}) || ...
            any(strcmp(name, {'rank', 'echelon_form', 'product_dimension', 'nullspace_basis', ...
                              'default_repeating', 'repeating_by_preference', ...
                              'is_repeating_set', ...
                              'pi_groups', 'rational_new', 'catalog'}));
end

function found = is_measured(name)
    % IS_MEASURED True for a function that accepts measured inputs.
    found = any(strcmp(name, ricemath_dimensional_measured()));
end

function [out, err] = slice_call(name, args)
    % SLICE_CALL Convert float vectors without broadcasting their independent lengths.
    count = 2;
    if strcmp(name, 'prototype_value')
        count = 4;
    end
    if numel(args) ~= count
        error('ricemath:dimensional:invalid_input', 'Wrong argument count');
    end
    indices = 2:(count - (count == 4));
    use_single = any(cellfun(@(value) isa(value, 'single'), args(indices)));
    for index = indices
        value = args{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:dimensional:invalid_input', 'Expected full real numeric vectors');
        end
        if use_single
            args{index} = single(value);
        else
            args{index} = double(value);
        end
    end
    if use_single
        name = [name '_f32'];
    end
    [out, err] = ricemath_dimensional_mex(name, args{:});
end

function err = finish_error(err, outputs)
    % FINISH_ERROR Render the core Display text and honor the public output form.
    if isempty(err)
        return
    end
    if strcmp(err.kind_name, 'invalid_input')
        err.message = ['invalid input ' err.field ': ' err.reason];
    else
        err.message = [strrep(err.kind_name, '_', ' ') ': ' err.reason];
    end
    if outputs < 2
        error(['ricemath:dimensional:' err.kind_name], '%s', err.message);
    end
end
